import { platform } from "nsh"
import { BackendError } from "../../bridge"
import { messageWarning } from "../../core/Notification"
import { t } from "../../lang"
import { confirm } from "../UI"
import { windowsPrivilege } from "../FlyEnvHelper/WindowsController"
import type { ProjectList, SaveProject } from "./Wire"

// Shared across project tabs, like the original ShellInitController.
let lastInstall = ""
let lastDirectory = ""
export function directoryWarning(message:string) {
  if (message && message !== lastDirectory) messageWarning("", message)
  lastDirectory = message
}
export function shellWarnings(list: ProjectList, syncing = false) {
  if (syncing || list.directoryWarning !== undefined) directoryWarning(list.directoryWarning ?? "")
  if (list.shellWarning && list.shellWarning !== lastInstall) {
    lastInstall = list.shellWarning
    messageWarning("",list.shellWarning)
  }
}

export async function saveEnvironment(
  args: SaveProject,
  dispatch: (request: SaveProject) => Promise<ProjectList>,
  current: () => boolean,
) {
  const windows = platform.os === "windows"
  async function submit() {
    try { return await dispatch(args) } catch (error) {
      if (!current() || !(error instanceof BackendError) || error.code !== "shellPermission") throw error
      const path = error.message
      if (windows ? !/^(?:[A-Za-z]:[\\/]|\\\\)/.test(path) : !path.startsWith("/")) throw error
      const visible = windows ? path.replace(/^\\\\\?\\UNC\\/i,"\\\\").replace(/^\\\\\?\\/,"") : path
      const message = windows ? "languageProjects.trustWindowsDirectory" : "languageProjects.trustDirectory"
      if (!await confirm(t("languageProjects.trustTitle"), t(message, { path:visible })) || !current()) return
      return dispatch({...args, shellDirectory:path})
    }
  }
  const result = await submit().catch(error => {
    if (!windows) throw error
    return windowsPrivilege.shell(error, (ticket,cancel) => dispatch({...args,shellResolution:{ticket,cancel}}), directoryWarning)
  })
  if (result) shellWarnings(result)
  return result
}
