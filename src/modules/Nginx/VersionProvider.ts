import { nginx, watchDownload } from "./Api"
import {
  StaticController,
  type Transfer,
  type ModuleStaticItem,
} from "../../core/Module/ModuleStaticItem"
import { t } from "../../lang/index"
import { fail, notify } from "../../core/Notification"
import { scan } from "./Store"
import { confirm } from "../../components/UI/index"
import type { VersionManagerProvider } from "../../components/VersionManager/Provider"

export function createVersionProvider(brew?: VersionManagerProvider["brew"]) {
  const source = new StaticController({
    catalog: () => nginx<ModuleStaticItem[]>("catalog"),
    watch: watchDownload,
    download: (request) => nginx<Transfer>("download", request),
    cancel: () => nginx<Transfer>("cancel"),
    uninstall: (request) => nginx("uninstall", request),
    confirmUninstall: (version) =>
      confirm(t("uninstall"), t("confirmRemove", { version })),
    refreshInstalled: scan,
    partial: (version) =>
      notify("refreshIncomplete", undefined, true, { version }),
    fail,
  })
  return {
    homepage: { label: "nginx.org", url: "https://nginx.org/en/download.html" },
    static: source,
    brew,
  }
}
