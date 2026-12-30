import { NginxLifecycle } from "./Lifecycle"
import { signal } from "nsh"
import { t } from "../../lang"
import { BackendError, request, type Service, type VersionPreferenceChange, type VersionPreferences as NginxPreferences } from "../../bridge"
import { nginx, type Installation } from "./Api"
import type { SelectedIdentity } from "./Wire"
import { fail as notifyFailure, messageError, notify } from "../../core/Notification"
import { InstalledController } from "../../core/Module/ModuleInstalledItem"
import { checkScanDirectories, noteKey, type NoteIdentity } from "../../core/Module/VersionPreferences"

const emptyProfile: NginxPreferences = { dirs: [], notes: {}, selected: "" }
export const profile = signal<NginxPreferences>(emptyProfile)
export const profileLoaded = signal(false)
let writes = Promise.resolve()
let profileRevision = 0
let savedIdentity: SelectedIdentity | undefined
function persistProfile(
  change: (saved: NginxPreferences) => NginxPreferences | undefined,
  choosing = false,
) {
  const owner = generation
  profileRevision++
  const write = writes.then(async () => {
    const expected = await request<NginxPreferences>("nginxPreferences.get")
    const value = change(expected)
    if (!value) return
    const next = await request<NginxPreferences>("nginxPreferences.saveChecked",
      { expected, value } satisfies VersionPreferenceChange)
    if (owner !== generation) return
    if (choosing) {
      savedIdentity = installations().find(row => row.bin === next.selected)
    }
    profile.set(next)
  })
  writes = write.catch(fail)
  return write
}
async function readProfile(current: () => boolean) {
  const revision = profileRevision
  const { identity, ...p } = await nginx.specific("versionProfile", {})
  if (!current()) return
  if (revision === profileRevision) {
    savedIdentity = identity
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
    if (current()) await installed.scan()
    return false
  }
  return scan(false)
}
export async function refreshVersionPreferences(current: () => boolean) {
  const revision = ++profileRevision
  await writes
  await readProfile(current)
  if (current() && await installed.refreshAfterChange() && profileRevision === revision) {
    const bin = profile().selected
    if (bin && installations().some(item => item.bin === bin)) selected.set(bin)
  }
}
export function selectVersion(bin: string) {
  selected.set(bin)
  void persistProfile(saved => ({ ...saved, selected: bin }), true).catch(() => {})
}
export function getNote(bin: string, row?: NoteIdentity) {
  const notes = profile().notes
  return notes[noteKey("nginx", notes, bin, row)] ?? ""
}
export function saveNote(bin: string, value: string, row?: NoteIdentity) {
  return persistProfile(saved => {
    const notes = { ...saved.notes }, text = value.trim().slice(0, 200)
    const key = noteKey("nginx", notes, bin, row)
    if (text) notes[key] = text
    else delete notes[key]
    return { ...saved, notes }
  })
}
export async function saveDirs(dirs: string[], expected?: readonly string[]) {
  await persistProfile(saved => {
    checkScanDirectories(saved.dirs, expected)
    return { ...saved, dirs }
  })
}
function failureKey(err: unknown) {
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
  return err instanceof BackendError ? keys[err.code] : undefined
}

export function fail(err: unknown) {
  notifyFailure(err, failureKey(err))
}

export function serviceFailure(err: unknown) {
  messageError(err, failureKey(err))
}

// Service rows and named startup groups both run through InstalledController's
// single-flight action. A failed stop must leave the old selection intact.
const lifecycle = new NginxLifecycle(() => new Error(t("nginxTimeout")), serviceFailure)
let generation = 0
async function startInstallation(bin: string, bound = false, interactive = true): Promise<Service> {
  const owner = generation
  const previous = service()
  if (previous?.state === "running" && previous.bin === bin && previous.pid) return previous
  if (previous?.state === "running" && previous.bin) {
    const stopped = await lifecycle.guard(nginx.stopVersion(previous.bin, interactive))
    if (stopped.state !== "stopped" || stopped.error) throw new Error(stopped.error || t("waitService"))
    // Polling may replace the snapshot during graceful shutdown. Only a
    // different operation or a replacement master supersedes this request.
    const observed = service()
    if (owner !== generation || !observed ||
        (observed.generation !== previous.generation && observed.generation !== stopped.generation) ||
        (observed.pid && observed.pid !== previous.pid)) throw new Error(t("busy"))
    service.set(stopped)
  }
  if (!installations().some(item => item.bin === bin && item.version)) throw new Error(t("wrongBinary"))
  if (selected() !== bin || profile().selected !== bin) selectVersion(bin)
  return bound ? nginx.startVersion(bin, interactive) : nginx.control("start", bin, interactive)
}

// The module owns its binary selection, service controller and persisted profile.
export const installed = new InstalledController<Installation>({
  scan: (force) => nginx.scanReport(profile().dirs, force),
  status: nginx.status,
  control: (action, bin, interactive) => action === "start" ? lifecycle.guard(startInstallation(bin, false, interactive)) : nginx.control(action, bin, interactive),
  startVersion: (bin, interactive) => lifecycle.guard(startInstallation(bin, true, interactive)),
  stopVersion: nginx.stopVersion,
  restartSaved: nginx.restartSaved,
  check: { run: nginx.check, checked: (output) => notify("checkOk", output) },
  fail: serviceFailure,
})
// Multiple readers can await the same poll. A command already reports its own failure.
let exited: number | undefined
const poll = installed.refreshStatus
installed.refreshStatus = async () => {
  const before = installed.service()
  if (!await poll()) return false
  const after = installed.service()
  if (before?.state === "running" && after?.state === "error" && after.error &&
      before.generation === after.generation && !installed.serviceBusy() && exited !== after.generation) {
    exited = after.generation
    messageError(after.error, "nginxExited")
  }
  return true
}
installed.serviceAction = lifecycle.wrap(installed.serviceAction)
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
  refreshStatus,
  invalidate,
  serviceAction,
  toggleService,
  saveWithRestart,
} = installed

export function invalidateInstalled() {
  generation++
  lifecycle.reset()
  exited = undefined
  savedIdentity = undefined
  profileLoaded.set(false)
  invalidate()
}

// Ordinary discovery mirrors Module.resetCurrentVersion. Package update jobs
// have their own refresh path and may explicitly preserve the prior preference.
export function scan(force = true) {
  return discoverAndSelect(() => installed.scan(force))
}

export function refreshAfterChange() {
  return discoverAndSelect(installed.refreshAfterChange)
}

async function discoverAndSelect(discover: () => Promise<boolean>) {
  const owner = generation
  await writes
  if (owner !== generation) return false
  const revision = profileRevision
  const saved = profile().selected
  const previous = savedIdentity?.bin === saved ? savedIdentity : installations().find(row => row.bin === saved)
  const ok = await discover()
  if (!ok || owner !== generation || revision !== profileRevision || !profileLoaded()) return ok
  const rows = installations()
  const match = previous
    ? rows.find(row => row.installDir === previous.installDir && row.version === previous.version)
    : rows.find(row => row.bin === saved)
  const choice = match ?? rows.find(row => !!row.version)
  if (!choice) return ok
  selected.set(choice.bin)
  if (choice.bin !== saved || (previous && !match)) {
    void persistProfile(current =>
      owner === generation && current.selected === saved && selected() === choice.bin
        ? { ...current, selected: choice.bin } : undefined,
      true,
    ).catch(() => {})
  }
  return ok
}
