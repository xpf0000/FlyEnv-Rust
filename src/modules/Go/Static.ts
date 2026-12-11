import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { confirm } from "../../components/UI"
import { StaticController } from "../../core/Module/ModuleStaticItem"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations } from "./Wire"

const go = new ModuleClient<Installation, Operations>("golang")

export function goStaticSource(refreshInstalled: () => Promise<boolean>) {
  return new StaticController({
    catalog: async () => (await go.catalog()).map(item => ({...item, name: "Go-" + item.version})),
    watch: go.watchDownload,
    download: go.download,
    cancel: go.cancel,
    uninstall: go.uninstall,
    confirmUninstall: version => confirm(t("uninstall"), t("confirmRemove", {version})),
    refreshInstalled,
    partial: version => notify("refreshIncomplete", undefined, true, {version}),
    fail,
  })
}
