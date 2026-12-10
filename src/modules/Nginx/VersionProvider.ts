import { platform } from "nsh"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { nginx } from "./Api"
import { StaticController } from "../../core/Module/ModuleStaticItem"
import { t } from "../../lang/index"
import { fail, notify } from "../../core/Notification"
import { refreshAfterChange } from "./Store"
import { confirm } from "../../components/UI/index"
import type { VersionManagerProvider } from "../../components/VersionManager/Provider"

export function createVersionProvider(brew?: VersionManagerProvider["brew"]) {
  const source = new StaticController({
    catalog: async () =>
      (await nginx.catalog()).map((item) => ({ ...item, name: "Nginx-" + item.version })),
    watch: nginx.watchDownload,
    download: nginx.download,
    cancel: nginx.cancel,
    uninstall: nginx.uninstall,
    confirmUninstall: (version) => confirm(t("uninstall"), t("confirmRemove", { version })),
    refreshInstalled: refreshAfterChange,
    partial: (version) => notify("refreshIncomplete", undefined, true, { version }),
    fail,
  })
  return {
    title: platform.os === "windows" ? "Nginx" : undefined,
    catalogs: new PackageSources(platform.os, true, nginx),
    homepage:
      platform.os === "linux"
        ? undefined
        : { label: "nginx.org", url: "https://nginx.org/en/download.html" },
    static: source,
    brew,
  }
}
