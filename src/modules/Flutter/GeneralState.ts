import { doctorReport } from "./Doctor"
import { computed, signal } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { fail, notify } from "../../core/Notification"
import type { AdvancedAction, AndroidReadiness, DeviceSummary, DoctorItem, Operations, SdkInfo } from "./Wire"

// The SDK, Doctor and two Android queries have independent outcomes. The module
// retains the command and its console when the page is temporarily unmounted.
export function generalState(client: ModuleClient<Installation, Operations>, current: () => boolean,
  refreshInstalled: () => Promise<boolean>) {
  const sdk = signal<SdkInfo | undefined>(undefined)
  const sdkLoading = signal(false)
  const doctor = signal<DoctorItem[]>([])
  const doctorLoading = signal(false)
  const android = signal<AndroidReadiness | undefined>(undefined)
  const devices = signal<DeviceSummary | undefined>(undefined)
  const showDirs = signal(false)
  const dir = signal("")
  const tab = signal("sdk")
  const active = signal<AdvancedAction | "">("")
  const output = signal("")
  let disposed = false
  let generation = 0
  let sdkRequest = 0
  const live = () => !disposed && current()
  const status = computed(() => {
    const info = sdk()
    const missing = sdkLoading() ? "Loading…" : "Not found"
    const passed = android()?.summary.passed ?? 0
    const total = android()?.summary.total ?? 0
    const online = devices()?.online ?? 0
    const count = devices()?.total ?? 0
    return [
      { key: "flutter", label: "Flutter", value: info?.flutterVersion || missing, ok: !!info?.flutterVersion },
      { key: "dart", label: "Dart", value: info?.dartVersion || missing, ok: !!info?.dartVersion },
      { key: "channel", label: "Channel", value: info?.channel || "—",
        ok: info?.channel === "stable" ? true : info?.channel ? null : false },
      { key: "android", label: "Android SDK", value: total ? passed + "/" + total + " ready" : "Unknown",
        ok: total && passed === total ? true : passed ? null : false },
      { key: "devices", label: "ADB Devices", value: count ? online + " online / " + count : "No devices",
        ok: online ? true : count ? null : false },
    ]
  })
  async function loadSdk(force = false) {
    if (!live() || (sdkLoading() && !force)) return
    const request = ++sdkRequest
    sdkLoading.set(true)
    showDirs.set(false)
    try {
      const result = await client.specific("sdkInfo", {})
      if (live() && request === sdkRequest) sdk.set(result)
    } catch (error) {
      if (live() && request === sdkRequest) fail(error)
    } finally {
      if (request === sdkRequest) sdkLoading.set(false)
    }
  }
  async function loadDoctor() {
    if (!live() || doctorLoading()) return
    doctorLoading.set(true)
    try {
      const result = await doctorReport(client)
      if (live()) doctor.set(result.items)
    } catch (error) {
      if (live()) fail(error)
    } finally { doctorLoading.set(false) }
  }
  function mount() {
    const id = ++generation
    const latest = () => live() && id === generation
    const failed = (error: unknown) => { if (latest()) fail(error) }
    // Doctor can hold the SDK startup lock while fetching its tools.
    void loadSdk().then(() => { if (latest()) void loadDoctor() })
    void client.specific("androidReadiness", {}).then(row => { if (latest()) android.set(row) }).catch(failed)
    void client.specific("androidDevices", {}).then(row => { if (latest()) devices.set(row.summary) }).catch(failed)
  }
  async function run(action: AdvancedAction, arg: string) {
    if (!live() || active()) return
    active.set(action)
    output.set("$ flutter " + action + (arg ? "  (" + arg + ")" : "") + "\n" + "─".repeat(48) + "\n")
    try {
      const data = await client.specific("advancedAction", { action, arg })
      if (!live()) return
      output.update(text => text + (data.output || data.message))
      notify(undefined, data.message, !data.ok)
    } catch (error) {
      if (live()) {
        output.update(text => text + (error instanceof Error ? error.message : String(error)))
        fail(error)
      }
    } finally {
      active.set("")
      // Flutter may have updated the checkout before a later step failed.
      if (live() && (action === "upgrade" || action === "channel-switch")) {
        void loadSdk(true)
        void refreshInstalled().catch(error => { if (live()) fail(error) })
      }
    }
  }
  return { sdk, sdkLoading, doctor, doctorLoading, android, showDirs, dir, tab, active, output,
    status, live, mount, loadSdk, loadDoctor, run, dispose: () => { disposed = true } }
}

export type GeneralState = ReturnType<typeof generalState>
