import { signal } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import { LogView } from "../../components/Log"
import { confirm } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail } from "../../core/Notification"
import { t } from "../../lang"

export function createApacheModule() {
  return lazyService({
    typeFlag: "apache", moduleType: "webServer", label: {en: "Apache", zh: "Apache"},
    icon: "apache", asideIndex: 1, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient("apache")
    const {list, provider} = serviceInstallationTable("apache", "Apache", client, current, {
      switchVersion: bin => client.control("start", bin),
    })
    const tab = signal("service")
    const docs = new VersionDocuments({
      current: list.current,
      target: async bin => ({kind: "apache:" + bin, bin}),
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      tools: kind => client.configToolsFor(kind),
      log: client.readLog, clear: client.clearLog, reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: {disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")},
    }, {configId: "apache-config-editor", logId: "apache-error-log", logLabel: () => t("errorLog"), language: "conf"})
    const log = (kind: "access" | "error", label: string) =>
      <LogView editorId={"apache-" + kind + "-log"} label={label} read={cursor => client.readLog(kind, cursor)}
        clear={() => client.clearLog(kind)} reveal={() => client.revealLog(kind)} fail={fail} />
    const tabs = [
      {id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} />},
      {id: "config", title: () => t("config"), page: docs.config},
      {id: "error", title: () => t("errorLog"), page: () => log("error", t("errorLog"))},
      {id: "access", title: () => t("accessLog"), page: () => log("access", t("accessLog"))},
    ]
    const scan = () => list.scan(false)
    return {
      page: () => <ModulePage id="apache-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      service: {running: list.running, disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService},
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || docs.busy(), dirty: docs.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() }, dispose: list.invalidate,
    }
  })
}
