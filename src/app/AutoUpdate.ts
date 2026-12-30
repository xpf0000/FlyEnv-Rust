import { openUrl } from "nsh"
import { AlertDialog } from "nsh/base"
import { checkForUpdate } from "nsh/updater"
import { t } from "../lang"

// The packaged runtime owns the update feed, platform, architecture and
// version comparison. With no native feed configured this resolves to null.
// Never supply Electron's manifest or let the updater install automatically.
export async function checkAtStartup(enabled = true) {
  if (!enabled) return
  try {
    const update = await checkForUpdate()
    if (!update) return
    const result = await AlertDialog.show({
      title: t("general.update.checkForUpdates"),
      description: t("general.update.update-available-message"),
      closeOnEscape: true,
      actions: [
        { id: "cancel", label: t("general.base.cancel"), role: "cancel" },
        { id: "log", label: t("general.update.view-update-log"), role: "default" },
        { id: "download", label: t("general.update.download-new-version") },
      ],
    })
    if (result.action === "log") await openUrl("https://github.com/xpf0000/FlyEnv/releases")
    if (result.action === "download") await openUrl(update.url)
  } catch {
    // The original automatic check is silent offline and on invalid releases.
  }
}
