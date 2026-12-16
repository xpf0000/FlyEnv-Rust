import { FlyEnv } from "flyenv-native"
import { AlertDialog } from "nsh/base"
import { notify } from "../../../../core/Notification"
import { callMemory, MemoryManager, openPath, reactiveBind } from "../manager"
import { MemoryT as T } from "../lang"
import { MemoryMaintenanceController } from "./maintenance-controller"

// Keep the original 120 s observation window. The worker owns the operation after dispatch.
function request<T>(method: string, ...args: unknown[]): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("operation_unknown")), 120_000)
    void callMemory<T>(method, ...args).then(
      value => { clearTimeout(timer); resolve(value) },
      error => { clearTimeout(timer); reject(error) }
    )
  })
}

const choose = async () => (await FlyEnv.chooseProjectDirectory()) ?? undefined
async function confirm(title: string, description: string, action: string, destructive = false) {
  const answer = await AlertDialog.show({
    title: T(title), description,
    actions: [
      { id: "cancel", label: T("cancel"), role: "cancel" },
      { id: "accept", label: T(action), role: destructive ? "destructive" : "default" }
    ]
  })
  return answer.action === "accept"
}

export const MemoryMaintenance = reactiveBind(new MemoryMaintenanceController({
  id: () => crypto.randomUUID(),
  choose,
  confirmRestore: () => confirm("maintenanceRestore", T("maintenanceRestoreConfirm"), "maintenanceRestoreConfirmAction", true),
  maintain: (kind, path, id) => request(kind === "backup" ? "backup" : "restoreBackup", path, id),
  status: id => request("maintenanceResult", id),
  inspect: () => request("inspectRecovery"),
  projects: fresh => MemoryManager.loadProjects(fresh),
  selectedProjectPath: () => {
    const target = MemoryManager.preferredTarget
    return "scope" in target && target.scope === "project" ? target.project_path : undefined
  },
  chooseProject: choose,
  confirmRelink: (project, path) => confirm("projectRelink",
    `${project.name}\n${project.project_path} → ${path}\n${T("projectRelinkConfirmHelp")}`, "projectRelinkConfirmAction"),
  relink: input => request("relinkProject", input),
  afterRelink: async receipt => {
    const result = await MemoryManager.applyProjectRelink(receipt)
    if (!result.success) throw new Error("project_relink_refresh_warning")
  },
  runtime: () => request("runtimeInfo"),
  openPath,
  afterRestore: async () => { MemoryManager.invalidateData() },
  notify: (type, key) => notify(undefined, T(key), type === "error")
}), ["projectsResult", "relinkOperation", "operation", "lastBackup", "lastRestore",
     "inspection", "runtimeResult", "checking", "opening", "directoryError"])
