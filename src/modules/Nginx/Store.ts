import { signal } from "nsh"
import { BackendError, request, type VersionPreferenceChange, type VersionPreferences as NginxPreferences } from "../../bridge"
import { nginx, type Installation } from "./Api"
import { fail as notifyFailure, notify } from "../../core/Notification"
import { InstalledController } from "../../core/Module/ModuleInstalledItem"
import { checkScanDirectories } from "../../core/Module/VersionPreferences"

const emptyProfile: NginxPreferences = { dirs: [], notes: {}, selected: "" }
export const profile = signal<NginxPreferences>(emptyProfile)
export const profileLoaded = signal(false)
let writes = Promise.resolve()
let profileRevision = 0
function persistProfile(change: (saved: NginxPreferences) => NginxPreferences) {
  profileRevision++
  const write = writes.then(async () => {
    const expected = await request<NginxPreferences>("nginxPreferences.get")
    const next = await request<NginxPreferences>("nginxPreferences.saveChecked",
      { expected, value: change(expected) } satisfies VersionPreferenceChange)
    profile.set(next)
  })
  writes = write.catch(fail)
  return write
}
async function readProfile(current: () => boolean) {
  const revision = profileRevision
  const p = await request<NginxPreferences>("nginxPreferences.get")
  if (!current()) return
  if (revision === profileRevision) {
    profile.set(p)
    selected.set(p.selected)
  }
  profileLoaded.set(true)
}
export async function ensureProfile() {
  await writes
  await readProfile(() => true)
}
export async function loadProfile(current = () => true) {
  try {
    await readProfile(current)
    if (!current()) return false
  } catch (err) {
    if (current()) fail(err)
    if (current()) await scan()
    return false
  }
  return scan(false)
}
export async function refreshVersionPreferences(current: () => boolean) {
  const revision = ++profileRevision
  await writes
  await readProfile(current)
  if (current() && await refreshAfterChange() && profileRevision === revision) {
    const bin = profile().selected
    if (bin && installations().some(item => item.bin === bin)) selected.set(bin)
  }
}
export function selectVersion(bin: string) {
  selected.set(bin)
  void persistProfile(saved => ({ ...saved, selected: bin })).catch(() => {})
}
export function saveNote(bin: string, value: string) {
  return persistProfile(saved => {
    const notes = { ...saved.notes }, text = value.trim().slice(0, 200)
    if (text) notes[bin] = text
    else delete notes[bin]
    return { ...saved, notes }
  })
}
export async function saveDirs(dirs: string[], expected?: readonly string[]) {
  await persistProfile(saved => {
    checkScanDirectories(saved.dirs, expected)
    return { ...saved, dirs }
  })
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
  notifyFailure(err, key)
}

// The module owns its binary selection, service controller and persisted profile.
export const installed = new InstalledController<Installation>({
  scan: (force) => nginx.scanReport(profile().dirs, force),
  status: nginx.status,
  control: nginx.control,
  startVersion: nginx.startVersion, stopVersion: nginx.stopVersion,
  restartSaved: nginx.restartSaved,
  check: { run: nginx.check, checked: (output) => notify("checkOk", output) },
  fail,
})
export const {
  installations,
  staleInstallations,
  scanError,
  issues,
  selected,
  service,
  serviceBusy,
  serviceInUse,
  fetching,
  current,
  running,
  scan,
  refreshStatus,
  refreshAfterChange,
  invalidate,
  serviceAction,
  toggleService,
  saveWithRestart,
} = installed

export function invalidateInstalled() {
  profileLoaded.set(false)
  invalidate()
}
