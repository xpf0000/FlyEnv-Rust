import { nginx } from "./Api"
import { StaticController } from "../../core/Module/ModuleStaticItem"
import { t } from "../../lang/index"
import { fail, notify } from "../../core/Notification"
import { refreshAfterChange } from "./Store"
import { confirm } from "../../components/UI/index"
import type { VersionManagerProvider } from "../../components/VersionManager/Provider"

export function createVersionProvider(brew?: VersionManagerProvider["brew"]) {
  const source = new StaticController({
    catalog: nginx.catalog,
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
    homepage: { label: "nginx.org", url: "https://nginx.org/en/download.html" },
    static: source,
    brew,
  }
}
