import type { ModuleClient } from "../../bridge/ModuleClient"
import { StaticController } from "../../core/Module/ModuleStaticItem"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { serviceInstallationTable } from "../ServiceManager/Installations"
import { managedRemoval } from "../ServiceManager/ManagedRemoval"

type Client = Pick<ModuleClient, "openInstallation" | "catalog" | "watchDownload" | "download" | "cancel" | "uninstall">

export function managedArchiveSource(name: string, label: string, client: Client,
  { list, provider, forgetRemoved }: ReturnType<typeof serviceInstallationTable>) {
  const removal = managedRemoval(client.openInstallation)
  const managed = (version: string) => list.installations().find(item =>
    item.source === "PoC" && item.version === version && item.bin === item.installDir + "/" + name &&
    item.installDir.endsWith("/" + name + "/packages/" + name + "-" + version))
  const source = new StaticController({
    // Rust rechecks the local files even on a one-hour catalog cache hit.
    refreshOnEnter: true,
    catalog: async () => (await client.catalog()).map(row => ({ ...row, name: label + "-" + row.version })),
    watch: client.watchDownload, download: client.download, cancel: client.cancel,
    confirmUninstall: async (version, identity) => {
      const item = managed(version)
      if (!item) throw new Error(t("versionDelete.changed"))
      return removal.ask(item, provider.notes!.get(item.bin), async () => {
        const row = (await client.catalog()).find(candidate => candidate.version === version)
        return !!identity && row?.removalIdentity === identity
      })
    },
    uninstall: async args => {
      const item = managed(args.version)
      if (!item || list.serviceBusy() || !args.removalIdentity) throw new Error(t("versionDelete.changed"))
      // Rust verifies the confirmation snapshot before stopping and again before removal.
      const result = await client.uninstall(args).finally(() => list.refreshStatus())
      if (result.warning) notify(name + ".cleanup", result.warning, true)
      await forgetRemoved(item.bin).catch(fail)
    },
    refreshInstalled: list.refreshAfterChange,
    installedWarning: message => notify("installed", message),
    partial: version => notify("refreshIncomplete", undefined, true, { version }), fail,
  })
  return { source, removal }
}
