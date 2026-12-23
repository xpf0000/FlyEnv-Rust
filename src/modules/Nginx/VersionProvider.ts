import { platform } from "nsh"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { FlyEnv } from "flyenv-native"
import { nginx, nginxPaths } from "./Api"
import { StaticController } from "../../core/Module/ModuleStaticItem"
import { t } from "../../lang/index"
import { fail, notify } from "../../core/Notification"
import { installed, profile, refreshAfterChange, refreshStatus } from "./Store"
import { managedRemoval } from "../../components/ServiceManager/ManagedRemoval"
import { confirm } from "../../components/UI/index"
import type { VersionManagerProvider } from "../../components/VersionManager/Provider"

export function createVersionProvider(sessions: TerminalSessions, brew?: VersionManagerProvider["brew"]) {
  const removal = managedRemoval(bin => FlyEnv.openServiceDataDirectory("nginx", bin))
  const source = new StaticController({
    catalog: async () =>
      (await nginx.catalog()).map((item) => ({ ...item, name: "Nginx-" + item.version })),
    watch: nginx.watchDownload,
    download: nginx.download,
    cancel: nginx.cancel,
    uninstall: async request => {
      const result = await nginx.uninstall(request).finally(refreshStatus)
      if (result.warning) fail(new Error(result.warning))
    },
    confirmUninstall: async (version, identity) => {
      if (platform.os !== "macos") return confirm(t("uninstall"), t("confirmRemove", { version }))
      const prefix = await nginxPaths.prefix()
      const installDir = prefix.slice(0, prefix.lastIndexOf("/")) + "/packages/nginx-" + version
      const item = { installDir, bin: installDir + "/sbin/nginx" }
      return removal.ask(item, profile().notes[item.bin] || "", async () => !!identity)
    },
    refreshInstalled: refreshAfterChange,
    partial: (version) => notify("refreshIncomplete", undefined, true, { version }),
    fail,
  })
  const catalogs = new PackageSources(platform.os, true, nginx)
  const operations: CatalogOperations = new CatalogOperations(sessions, catalogs, {
    module: "nginx", label: "Nginx", portPresenceOnly: platform.os === "macos",
    // Homebrew upgrade refreshes keep the previous version preference.
    installed: () => operations.updates.owns("nginx") && operations.updates.phase() === "refreshing"
      ? installed.refreshAfterChange() : refreshAfterChange(),
  })
  return {
    title: platform.os === "windows" ? "Nginx" : undefined,
    catalogs, operations,
    homepage:
      platform.os === "linux"
        ? undefined
        : { label: "nginx.org", url: "https://nginx.org/en/download.html" },
    static: source,
    removal,
    brew,
  }
}
