import { signal } from "nsh"
import { BackendError, request, type Service } from "../../bridge"
import { nginx, type Installation } from "./Api"
import { fail as notifyFailure, notify } from "../../core/Notification"
import { InstalledController } from "../../core/Module/ModuleInstalledItem"

interface NginxPreferences {
  dirs: string[]
  notes: Record<string, string>
  selected: string
}
const emptyProfile: NginxPreferences = { dirs: [], notes: {}, selected: "" }
export const profile = signal<NginxPreferences>(emptyProfile)
let writes = Promise.resolve()
let profileRevision = 0
function persistProfile(value: NginxPreferences) {
  profileRevision++
  profile.set(value)
  const write = writes.then(() => request("nginxPreferences.save", { ...value })).then(() => {})
  writes = write.catch(fail)
  return write
}
export async function loadProfile() {
  const revision = profileRevision
  try {
    const p = await request<NginxPreferences>("nginxPreferences.get")
    if (revision === profileRevision) {
      profile.set(p)
      selected.set(p.selected)
    }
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
  if (fetching()) await scan()
  await scan()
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
const installed = new InstalledController<Installation>({
  scan: () => nginx<Installation[]>("scan", { dirs: profile().dirs }),
  status: () => nginx<Service>("status"),
  control: (action, bin) => nginx<Service>(action, { bin }),
  check: (bin) => nginx<{ output: string }>("check", { bin }),
  checked: (output) => notify("checkOk", output),
  fail,
})
export const {
  installations,
  selected,
  service,
  serviceBusy,
  fetching,
  current,
  running,
  scan,
  refreshStatus,
  serviceAction,
  toggleService,
} = installed
