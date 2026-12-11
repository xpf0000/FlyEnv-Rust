import { openUrl, signal } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import { confirm, IconButton } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { DocumentController } from "../../core/Module/DocumentController"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Installation } from "../../bridge"
import type { Operations } from "./Wire"

registerMessages("mailpit", { inbox: ["Open Mailpit inbox", "打开 Mailpit 收件箱"], log: ["Log", "日志"],
  logChanged: ["Reload the Mailpit log before clearing it.", "请重新加载 Mailpit 日志后再清空。"],
  stopped: ["Start Mailpit to open the inbox.", "请先启动 Mailpit 再打开收件箱。"] })

export function createMailpitModule() {
  return lazyService({
    typeFlag: "mailpit", moduleType: "emailServer", label: {en: "Mailpit", zh: "Mailpit"},
    icon: "mailpit", asideIndex: 13, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("mailpit")
    const {list, provider} = serviceInstallationTable("mailpit", "Mailpit", client, current, {
      switchVersion: bin => client.control("start", bin),
    })
    const tab = signal("service")
    const document = new DocumentController({
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig), fail,
      discard: () => confirm(t("reload"), t("discard")), saved: file => notify("saved", file.path),
    })
    const openInbox = async () => {
      try {
        const url = await client.specific("webUrl", {})
        if (!current()) return
        if (!url) throw new Error(t("mailpit.stopped"))
        await openUrl(url)
      } catch (error) { if (current()) fail(error) }
    }
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} tools={() =>
          <If when={list.running()}><IconButton name="http" id="mailpit-open-inbox" label={t("mailpit.inbox")}
            onPress={() => void openInbox()} /></If>} />},
      {id: "config", title: () => t("config"), page: () =>
        <Configuration editorId="mailpit-config-editor" language="conf" document={document} tools={client.configTools}
          check={{disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")}} />},
      {id: "logs", title: () => t("mailpit.log"), page: () =>
        <LogView editorId="mailpit-log" label="Mailpit" read={cursor => client.readLog("server", cursor)}
          reveal={() => client.revealLog("server")} clear={(cursor) => {
            if (!cursor) throw new Error(t("mailpit.logChanged"))
            return client.clearLog("server", cursor.id)
          }} fail={fail} />},
    ]
    const scan = () => list.scan(false)
    return {
      page: () => <ModulePage id="mailpit-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      service: {running: list.running, disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService},
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || document.saving(), dirty: document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() }, dispose: list.invalidate,
    }
  })
}
