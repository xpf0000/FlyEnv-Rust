import { signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { confirm } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("memcached", {
  options: ["Startup Options", "启动选项"],
  output: ["Standard Output", "标准输出"],
  diagnostic: ["Diagnostic Log", "诊断日志"],
})

export function createMemcachedModule() {
  return lazyService({
    typeFlag: "memcached", moduleType: "cacheAndQueue", label: { en: "Memcached", zh: "Memcached" },
    icon: "memcached", asideIndex: 10, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("memcached")
    const { list, provider } = serviceInstallationTable("memcached", "Memcached", client, current)
    const tab = signal("service")
    const documents = new VersionDocuments({
      current: list.current,
      target: async bin => {
        const target = await client.specific("documentTarget", { bin })
        return { kind: target.kind, logs: { out: target.stdoutKind, error: target.stderrKind } }
      },
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      tools: key => client.configToolsFor(key),
      log: client.readLog,
      clear: client.clearLog,
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: { disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") },
    }, {
      configId: "memcached-config-editor", logId: "memcached-error-log", logName: "error",
      logLabel: () => t("memcached.diagnostic"),
    })
    const tabs = [
      { id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} /> },
      { id: "config", title: () => t("memcached.options"), page: documents.config },
      { id: "error-log", title: () => t("memcached.diagnostic"), page: documents.log },
      { id: "output", title: () => t("memcached.output"), page: () =>
        documents.logPage("memcached-output-log", () => t("memcached.output"), "out") },
    ]
    const scan = () => list.scan(false)
    return {
      page: () => <ModulePage id="memcached-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse,
      inUse: () => list.serviceInUse() || documents.busy(),
      dirty: documents.dirty,
      tick: () => { void list.refreshStatus() },
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: list.invalidate,
    }
  })
}
