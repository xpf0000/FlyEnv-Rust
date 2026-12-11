import { signal } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import { confirm } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { t } from "../../lang"
import type { Operations } from "./Wire"
import { Profiles } from "./Profiles"

export function createPostgresModule() {
  return lazyService({
    typeFlag: "postgresql", moduleType: "dataBaseServer", label: { en: "PostgreSQL", zh: "PostgreSQL" },
    icon: "postgresql", asideIndex: 9, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("postgresql")
    const { list, provider } = serviceInstallationTable("postgresql", "PostgreSQL", client, current)
    const tab = signal("service")
    const profileRevision = signal(0)
    const profileBusy = signal(false)
    if (provider.service) {
      const service = provider.service
      provider.service = { ...service, busy: () => profileBusy() || service.busy() }
    }
    const document = new VersionDocuments({
      current: list.current,
      target: bin => client.specific("documentTarget", { bin }),
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      tools: key => client.configToolsFor(key),
      log: client.readLog,
      clear: client.clearLog,
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: { disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") },
    }, {
      configId: "postgresql-config-editor", logId: "postgresql-log", language: "conf", logLabel: () => t("errorLog"),
    })
    const Config = document.config
    const tools = () => <Profiles client={client} bin={list.running() ? list.service()?.bin ?? "" : list.selected()} running={list.running()}
      disabled={list.serviceBusy() || document.busy() || document.dirty()} busy={profileBusy()} setBusy={profileBusy.set}
      afterChange={() => profileRevision.update(value => value + 1)} />
    const tabs = [
      { id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} tools={tools} /> },
      { id: "config", title: () => t("config"), page: () =>
        <Each of={[profileRevision()]} key={value => value}>{() => <Config />}</Each> },
      { id: "logs", title: () => t("errorLog"), page: () =>
        <Each of={[profileRevision()]} key={value => value}>{() => document.log()}</Each> },
    ]
    const scan = () => list.scan(false)
    return {
      page: () => <ModulePage id="postgresql-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      service: {
        running: list.running,
        disabled: () => profileBusy() || list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => profileBusy() || list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse,
      tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || profileBusy() || document.busy(),
      dirty: document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: list.invalidate,
    }
  })
}
