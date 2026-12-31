import type { ModuleClient } from "../../bridge/ModuleClient"
import { StaticController, type StaticOperations } from "../../core/Module/ModuleStaticItem"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { installationTable, serviceInstallationTable } from "../ServiceManager/Installations"
import { confirmedDirectory } from "./RemovalIdentity"
import { managedRemoval } from "../ServiceManager/ManagedRemoval"

type Client = Pick<ModuleClient, "openInstallation" | "catalog" | "watchDownload" | "download" | "cancel" | "uninstall">

export function managedArchiveSource(name: string, label: string, client: Client,
  { list, provider, forgetRemoved }: Pick<ReturnType<typeof serviceInstallationTable | typeof installationTable>,
    "list" | "provider" | "forgetRemoved">,
  layout?: {
    prefix?: string
    executable?: string
    /** Runtime sources keep a populated catalog when revisited. Verify the exact
     * disk receipt locally when opening their removal confirmation. */
    localRemoval?: ModuleClient["removalIdentity"]
    refreshOnTransferEnd?: boolean
    display?(version: string): { name: string; displayVersion?: string }
    current?(): boolean
    onError?: StaticOperations["fail"]
    matches?(directory: string, bin: string, version: string): boolean
    refreshStatus?(): Promise<unknown>
  }) {
  const removal = managedRemoval(client.openInstallation)
  const managed = (version: string, identity?: string) => {
    // Original FlyEnv snapshots include the exact directory next to the digest.
    // Use only a scanned entry. Rust revalidates the entire token on deletion.
    const directory = confirmedDirectory(identity)
    if (directory) {
      return list.installations().find(item => item.installDir === directory && item.version === version) ??
        (layout?.matches ? list.issues().find(item => item.installDir === directory &&
          layout.matches?.(directory, item.bin, version)) : undefined)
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
  const noteIdentity = (item: NonNullable<ReturnType<typeof managed>>) => "version" in item ? item :
    { ...item, version: provider.issueVersion?.(item), unverified: true }
  let confirmed: { version: string; token: string; row: ReturnType<typeof noteIdentity> } | undefined
  const operations: StaticOperations = {
    refreshOnEnter: !layout?.localRemoval,
    refreshOnTransferEnd: layout?.refreshOnTransferEnd,
    catalog: async () => (await client.catalog()).map(row => ({
      ...row, ...(layout?.display?.(row.version) ?? { name: label + "-" + row.version }),
    })),
    watch: client.watchDownload, download: client.download, cancel: client.cancel,
    confirmUninstall: async (version, identity) => {
      // Project pages may open the source tab before the installed table.
      if (!managed(version, identity)) await list.scan(false)
      const item = managed(version, identity)
      if (!item) throw new Error(t("versionDelete.changed"))
      const row = noteIdentity(item)
      const answer = await removal.ask(item, provider.notes!.get(item.bin, row), async () => {
        if (layout?.localRemoval) return !!identity && await layout.localRemoval(version) === identity
        const row = (await client.catalog()).find(candidate => candidate.version === version)
        return !!identity && row?.removalIdentity === identity
      })
      if (layout?.localRemoval) confirmed = answer && identity ? { version, token: identity, row } : undefined
      return answer
    },
    uninstall: async args => {
      const snapshot = confirmed
      confirmed = undefined
      const item = managed(args.version, args.removalIdentity)
      if (!item || ("serviceBusy" in list && list.serviceBusy()) || !args.removalIdentity) throw new Error(t("versionDelete.changed"))
      if (layout?.localRemoval && (!snapshot || snapshot.token !== args.removalIdentity ||
        snapshot.version !== args.version || snapshot.row.bin !== item.bin || snapshot.row.installDir !== item.installDir))
        throw new Error(t("versionDelete.changed"))
      // Rust verifies the confirmation snapshot before stopping and again before removal.
      const result = await client.uninstall(args).finally(() => {
        if (layout?.current?.() === false) return
        return "refreshStatus" in list ? list.refreshStatus() : layout?.refreshStatus?.().catch(fail)
      })
      if (layout?.current?.() === false) return
      if (result.warning) notify(name + ".cleanup", result.warning, true)
      await forgetRemoved(item.bin, snapshot?.row ?? noteIdentity(item)).catch(fail)
    },
    refreshInstalled: list.refreshAfterChange,
    installedWarning: message => notify("installed", message),
    partial: version => notify("refreshIncomplete", undefined, true, { version }),
    fail: layout?.onError ?? fail,
  }
  return { source: new StaticController(operations), removal, operations }
}
