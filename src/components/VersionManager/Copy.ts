import { Clipboard } from "nsh"
import { fail, messageError, messageSuccess, notify } from "../../core/Notification"
import { t } from "../../lang"

// Static copies the asset URL. Homebrew copies the short command shown in the
// tooltip, independently of the fully qualified command used for execution.
export async function copyCommand(command: string, successKey?: string) {
  if (!command) return
  try {
    const result = await Clipboard.writeText(command)
    if (successKey) {
      if (result === "failed") messageError(t("clipboardError"), "")
      else messageSuccess(successKey)
    } else notify(result === "failed" ? "clipboardError" : "copied", undefined, result === "failed")
  } catch (error) {
    if (successKey) messageError(error)
    else fail(error)
  }
}
