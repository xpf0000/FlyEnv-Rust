import { signal } from "nsh"
import { BackendError, nginx, request, type Installation, type Service } from "./bridge"
import { t } from "./i18n"

export const installations = signal<Installation[]>([])
interface NginxPreferences {
  dirs: string[]
  notes: Record<string, string>
  selected: string
}
const emptyProfile: NginxPreferences = { dirs: [], notes: {}, selected: "" }
export const profile = signal<NginxPreferences>(emptyProfile)
export const selected = signal("")
let writes = Promise.resolve()
function persistProfile(value: NginxPreferences) {
  profile.set(value)
  const write = writes.then(() => request("nginxPreferences.save", { ...value })).then(() => {})
  writes = write.catch(fail)
  return write
}
export async function loadProfile() {
  try {
    const p = await request<NginxPreferences>("nginxPreferences.get")
    profile.set(p)
    selected.set(p.selected)
  } catch (err) {
    fail(err)
  }
  await scan()
}
export function selectVersion(bin: string) {
  selected.set(bin)
  void persistProfile({ ...profile(), selected: bin }).catch(() => {})
}
export function saveNote(bin: string, value: string) {
  const notes = { ...profile().notes, [bin]: value.trim().slice(0, 200) }
  return persistProfile({ ...profile(), notes })
}
export async function saveDirs(dirs: string[]) {
  await persistProfile({ ...profile(), dirs })
  await scan()
}
export const service = signal<Service | null>(null)
export const serviceBusy = signal(false)
export const fetching = signal(false)
export const current = () => installations().find((v) => v.bin === selected())
export const running = () => service()?.state === "running"
export interface Notice {
  key?: string
  detail?: string
  params?: Record<string, string | number>
  time: string
  bad: boolean
}
export const notices = signal<Notice[]>([])
export const notice = signal<Notice | null>(null)
let timeout: ReturnType<typeof setTimeout> | undefined
export function notify(key?: string, detail?: string, bad = false, params?: Notice["params"]) {
  const event = { key, detail, params, bad, time: new Date().toLocaleTimeString() }
  notices.update((items) => [event, ...items].slice(0, 60))
  notice.set(event)
  clearTimeout(timeout)
  timeout = setTimeout(() => notice.set(null), bad ? 12000 : 4000)
}
export function message(e: Notice): string {
  return [e.key ? t(e.key, e.params) : "", e.detail].filter(Boolean).join(" · ")
}
export function fail(err: unknown) {
  const keys: Record<string, string> = {
    portInUse: "portInUse",
    permission: "permission",
    missing: "missing",
    nginx: "invalidConfig",
    conflict: "conflict",
    busy: "busy",
    selection: "wrongBinary",
    size: "fileLimit",
    network: "networkError",
    catalog: "networkError",
    archive: "invalidArchive",
    archivePath: "invalidArchive",
    checksum: "invalidArchive",
    signature: "invalidArchive",
    outsideRoot: "managedOnly",
    ownership: "managedOnly",
    running: "waitService",
    inUse: "waitService",
  }
  const key = err instanceof BackendError ? keys[err.code] : undefined
  notify(key || "operationFailed", err instanceof Error ? err.message : String(err), true)
}
export async function scan() {
  if (fetching()) return
  fetching.set(true)
  try {
    const list = await nginx<Installation[]>("scan", { dirs: profile().dirs })
    installations.set(list)
    if (!list.some((v) => v.bin === selected()))
      selected.set(list.find((v) => v.bin === service()?.bin)?.bin ?? list[0]?.bin ?? "")
  } catch (err) {
    fail(err)
  } finally {
    fetching.set(false)
  }
}
let statusPending = false
let revision = 0
let previousStatusError = ""
export async function refreshStatus() {
  if (statusPending) return
  statusPending = true
  const gen = revision
  try {
    const value = await nginx<Service>("status")
    if (gen === revision) {
      service.set(value)
      previousStatusError = ""
    }
  } catch (err) {
    const detail = String(err)
    if (detail !== previousStatusError) {
      fail(err)
      previousStatusError = detail
    }
  } finally {
    statusPending = false
  }
}
export async function serviceAction(
  action: "start" | "stop" | "restart" | "check",
  bin = selected(),
) {
  if (serviceBusy() || (!bin && action !== "stop")) return false
  serviceBusy.set(true)
  revision++
  try {
    if (action === "check") {
      const result = await nginx<{ output: string }>("check", { bin })
      notify("checkOk", result.output.trim())
    } else {
      const value = await nginx<Service>(action, { bin })
      service.set(value)
      if (value.error) notify(undefined, value.error, true)
      if (value.state === "error") return false
    }
    return true
  } catch (err) {
    fail(err)
    return false
  } finally {
    revision++
    serviceBusy.set(false)
    void refreshStatus()
  }
}
export function toggleService() {
  void serviceAction(
    running() ? "stop" : "start",
    running() ? (service()!.bin ?? selected()) : selected(),
  )
}
