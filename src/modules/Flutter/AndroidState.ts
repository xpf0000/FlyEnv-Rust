import { doctorReport, releaseDoctorReport } from "./Doctor"
import { Clipboard, computed, openUrl, signal } from "nsh"
import { AlertDialog } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { AndroidDevices, AndroidReadiness, DeviceAction, Doctor, DoctorItem, FixAction, Operations, QuickAction } from "./Wire"

registerMessages("flutterAndroid", {
  missing: ["Android SDK not detected", "未检测到 Android SDK"],
  hint: ["FlyEnv does not install the Android SDK automatically. Install the SDK using Android Studio or the official Android command-line tools.",
    "FlyEnv 不会自动安装 Android SDK。请通过 Android Studio 或 Android 官方命令行工具安装 SDK。"],
  studio: ["Install Android Studio", "安装 Android Studio"],
  tools: ["Android command-line tools", "Android 命令行工具"],
  after: ["After installing the SDK, return to FlyEnv, click Refresh, then use Auto-fix to configure the environment.",
    "安装 SDK 后，请返回 FlyEnv，点击刷新（Refresh），然后使用 Auto-fix 配置环境。"],
  empty: ["No Data", "暂无数据"],
  timeout: ["Flutter doctor request timed out", "Flutter doctor 请求超时"],
  project: ["Please select Flutter project directory first", "请先选择 Flutter 项目目录"],
  openFailed: ["Failed to open the selected location", "无法打开所选位置"],
})
export const tr = (key: string) => t("flutterAndroid." + key)

export function androidState(client: ModuleClient<Installation, Operations>, current: () => boolean) {
  let disposed = false
  const live = () => !disposed && current()
  // Invalidate earlier probes after edits, including a refresh already in progress.
  function query<T>(read: () => Promise<T>, timeout = 0, expire?: (request: Promise<T>) => void) {
    const data = signal<T | undefined>(undefined)
    const loading = signal(false)
    let sequence = 0
    let timer: ReturnType<typeof setTimeout> | undefined
    async function load(force = false) {
      if (!live() || (!force && loading())) return
      const id = ++sequence
      clearTimeout(timer)
      loading.set(true)
      try {
        const request = read()
        if (timeout) timer = setTimeout(() => {
          if (id !== sequence || !live()) return
          // Release the button without starting another probe. A late answer
          // remains useful until a retry supersedes it or this page closes.
          expire?.(request)
          loading.set(false)
          notify("flutterAndroid.timeout", undefined, true)
        }, timeout)
        const response = await request
        if (live() && id === sequence) data.set(response)
      } catch (error) {
        if (live() && id === sequence) fail(error)
      } finally {
        if (id === sequence) {
          clearTimeout(timer)
          loading.set(false)
        }
      }
    }
    return { data, loading, load, dispose: () => { ++sequence; clearTimeout(timer) } }
  }
  const readiness = query<AndroidReadiness>(() => client.specific("androidReadiness", {}))
  const devices = query<AndroidDevices>(() => client.specific("androidDevices", {}))
  const doctor = query<Doctor>(() => doctorReport(client), 45000, request => releaseDoctorReport(client, request))
  const probes = [readiness, devices, doctor]
  const refresh = (force = false) => probes.forEach(probe => void probe.load(force && probe !== doctor))
  const sdk = computed(() => readiness.data()?.checks.find(check => check.key === "sdk" && check.ok)?.value ?? "")
  const checks = computed<DoctorItem[]>(() => {
    const report = doctor.data()
    if (report?.items.length) return report.items
    return (report?.raw ?? "").split("\n").map(line => line.trim()).filter(Boolean).slice(0, 80)
      .map(title => ({ status: "unknown", title, details: [] }))
  })
  const fixing = signal(false)
  const acting = signal(false)
  const running = signal(false)
  const project = signal("")
  const log = signal("")
  const reportError = (error: unknown) => { if (live()) fail(error) }
  async function fix(action: FixAction) {
    if (!live() || fixing()) return
    fixing.set(true)
    try {
      const result = await client.specific("androidAutoFix", { action, confirmed: true })
      if (!live()) return
      const details = result.results.filter(row => !row.ok).map(row => row.message).filter(Boolean)
      notify(undefined, [result.message, ...details].filter(Boolean).join("\n"), !result.ok)
    } catch (error) {
      reportError(error)
    } finally {
      fixing.set(false)
      if (live()) refresh(true)
    }
  }
  async function device(action: DeviceAction, deviceId: string) {
    if (!live() || !deviceId || acting()) return
    acting.set(true)
    try {
      const result = await client.specific("androidDeviceAction", { action, deviceId })
      if (!live()) return
      if (!result.ok) return notify(undefined, result.message, true)
      if (action === "info") {
        await AlertDialog.show({ title: "Device Info - " + deviceId,
          description: "State: " + (result.state || "-") + "\n\n" + (result.details || "-"),
          actions: [{ id: "ok", label: "OK", role: "default" }] })
      } else {
        devices.data.update(prev => prev && ({ ...prev, targetDevice: result.targetDevice }))
        notify(undefined, result.message)
        void devices.load(true)
      }
    } catch (error) { reportError(error) }
    finally { acting.set(false) }
  }
  async function copy() {
    const raw = doctor.data()?.raw
    if (!raw) return
    try {
      const result = await Clipboard.writeText(raw)
      if (live()) notify(result === "failed" ? "clipboardError" : "copied", undefined, result === "failed")
    } catch (error) { reportError(error) }
  }
  async function browse() {
    try {
      const path = await FlyEnv.chooseProjectDirectory(true)
      if (live() && path) project.set(path)
    } catch (error) { reportError(error) }
  }
  async function open(path: string) {
    if (!live() || !path) return
    try {
      const opened = await client.specific("openDirectory", { path })
      if (live() && !opened) notify("flutterAndroid.openFailed", undefined, true)
    } catch (error) { reportError(error) }
  }
  async function guide(suffix: "/install" | "#command-tools") {
    try {
      const result = await openUrl("https://developer.android.com/studio" + suffix)
      if (live() && !result.opened) notify("flutterAndroid.openFailed", undefined, true)
    } catch (error) { reportError(error) }
  }
  async function run(action: QuickAction) {
    if (!live() || running()) return
    const projectDir = project().trim()
    if (!projectDir) return notify("flutterAndroid.project", undefined, true)
    running.set(true)
    log.set("Running " + action + "...\n")
    try {
      const data = await client.specific("quickAction", { action, projectDir })
      if (!live()) return
      log.set(data.output || data.message)
      notify(undefined, data.message, !data.ok)
    } catch (error) {
      if (live()) log.update(text => text + (error instanceof Error ? error.message : String(error)))
      reportError(error)
    } finally { running.set(false) }
  }
  return { readiness, devices, doctor, checks, sdk, fixing, acting, running, project, log,
    fix, device, copy, browse, open, guide, run, refresh,
    pending: () => fixing() || acting() || running(),
    dispose: () => { disposed = true; probes.forEach(probe => probe.dispose()) } }
}
export type AndroidState = ReturnType<typeof androidState>
