import type { ModuleClient } from "../../bridge/ModuleClient"
import { StaticController, type StaticOperations } from "../../core/Module/ModuleStaticItem"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { installationTable, serviceInstallationTable } from "../ServiceManager/Installations"
import { managedRemoval } from "../ServiceManager/ManagedRemoval"

type Client = Pick<ModuleClient, "openInstallation" | "catalog" | "watchDownload" | "download" | "cancel" | "uninstall">

export function managedArchiveSource(name: string, label: string, client: Client,
  { list, provider, forgetRemoved }: Pick<ReturnType<typeof serviceInstallationTable | typeof installationTable>,
    "list" | "provider" | "forgetRemoved">,
  layout?: {
    prefix?: string
    executable?: string
    current?(): boolean
    onError?: StaticOperations["fail"]
    matches?(directory: string, bin: string, version: string): boolean
    refreshStatus?(): Promise<unknown>
  }) {
  const removal = managedRemoval(client.openInstallation)
  const managed = (version: string, identity?: string) => {
    // Original FlyEnv snapshots include the exact directory next to the digest.
    // Use only a scanned entry. Rust revalidates the entire token on deletion.
    if (identity && /^\["[a-f0-9]{64}","\//.test(identity)) {
      const [digest, directory] = JSON.parse(identity)
      if (typeof digest !== "string" || typeof directory !== "string") return
      return list.installations().find(item => item.installDir === directory && item.version === version)
    }
    const matches = (item: { source: string; bin: string; installDir: string }) =>
      item.source === "PoC" && (layout?.matches?.(item.installDir, item.bin, version) ??
        (item.bin === item.installDir + "/" + (layout?.executable ?? name) &&
          item.installDir.endsWith("/" + name + "/packages/" + (layout?.prefix ?? name) + "-" + version)))
    // A missing dependency may prevent a probe. Never promote such a row to
    // an installation. Removal still requires the exact catalog receipt.
    return list.installations().find(matches) ??
      list.issues().find(matches)
  }
  const operations: StaticOperations = {
    // Rust rechecks the local files even on a one-hour catalog cache hit.
    refreshOnEnter: true,
    catalog: async () => (await client.catalog()).map(row => ({ ...row, name: label + "-" + row.version })),
    watch: client.watchDownload, download: client.download, cancel: client.cancel,
    confirmUninstall: async (version, identity) => {
      // Project pages may open the source tab before the installed table.
      if (!managed(version, identity)) await list.scan(false)
      const item = managed(version, identity)
      if (!item) throw new Error(t("versionDelete.changed"))
      return removal.ask(item, provider.notes!.get(item.bin), async () => {
        const row = (await client.catalog()).find(candidate => candidate.version === version)
        return !!identity && row?.removalIdentity === identity
      })
    },
    uninstall: async args => {
      const item = managed(args.version, args.removalIdentity)
      if (!item || ("serviceBusy" in list && list.serviceBusy()) || !args.removalIdentity) throw new Error(t("versionDelete.changed"))
      // Rust verifies the confirmation snapshot before stopping and again before removal.
      const result = await client.uninstall(args).finally(() => {
        if (layout?.current?.() === false) return
        return "refreshStatus" in list ? list.refreshStatus() : layout?.refreshStatus?.().catch(fail)
      })
      if (layout?.current?.() === false) return
      if (result.warning) notify(name + ".cleanup", result.warning, true)
      await forgetRemoved(item.bin).catch(fail)
    },
    refreshInstalled: list.refreshAfterChange,
    installedWarning: message => notify("installed", message),
    partial: version => notify("refreshIncomplete", undefined, true, { version }),
    fail: layout?.onError ?? fail,
  }
  return { source: new StaticController(operations), removal, operations }
}
