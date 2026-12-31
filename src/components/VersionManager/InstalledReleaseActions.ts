import type { Installation, InstallationIssue } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { messageError } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { serviceInstallationTable } from "../ServiceManager/Installations"
import type { managedRemoval } from "../ServiceManager/ManagedRemoval"
import { confirm } from "../UI"
import type { StaticSource } from "./Provider"
import type { windowsReleaseLayout } from "./RemovalIdentity"

registerMessages("installedRelease", {
  delete: ["Delete", "删除"],
  custom: ["This version is a custom path version, confirm not displayed?", "此版本为用户自定义版本, 确定不再显示?"],
})

type Row = Installation | InstallationIssue

// The Windows service menu is usable before the online catalog has been
// opened. External programs only get a reveal action. A matching custom path
// removes its scan entry and note without granting access to delete files.
export function installedReleaseActions(
  { provider, list }: ReturnType<typeof serviceInstallationTable>,
  identity: ModuleClient["removalIdentity"],
  source: StaticSource,
  removal: ReturnType<typeof managedRemoval>,
  layout: ReturnType<typeof windowsReleaseLayout>,
  current: () => boolean,
) {
  const pending = new Set<string>()
  const remove = async (item: Row) => {
    const { bin, installDir } = item
    if (pending.has(bin) || !current()) return
    pending.add(bin)
    try {
      const dirs = provider.directories!
      const original = [...dirs.get()]
      const notes = provider.notes!
      const row = "version" in item ? item : { installDir, unverified: true }
      const note = notes.get(bin, row)
      const at = original.findIndex(d => d.length > 0 && bin.includes(d))
      if (at >= 0) {
        const text = t("installedRelease.custom") + (note ? "\n" + t("note") + "　" + note : "")
        if (!await confirm(t("versionDelete.attention"), text) || !current()) return
        if (list.running() && list.service()?.bin === bin) void list.serviceAction("stop", bin, true)
        await dirs.save(original.filter((_, index) => index !== at), original)
        try { await notes.save(bin, "", row) } finally { await dirs.refresh() }
        return
      }
      const version = layout.release(item)
      const token = version && layout.matches(installDir, bin, version) ? await identity(version) : null
      if (!current()) return
      if (token && layout.belongs(item, version, token)) {
        await source.uninstall({ version, url: "", installed: true, managed: true, removalIdentity: token })
      } else {
        await removal.ask(item, note, async () => false)
      }
    } catch (error) {
      if (current()) messageError(error)
    } finally {
      pending.delete(bin)
    }
  }
  return (item: Row) => [{
    id: "delete-version", icon: "trash", label: t("installedRelease.delete"), run: () => { void remove(item) },
  }]
}
