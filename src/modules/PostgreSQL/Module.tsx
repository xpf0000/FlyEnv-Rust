import { platform, signal } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { confirm } from "../../components/UI"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { t } from "../../lang"
import type { Operations } from "./Wire"
import { LogView } from "../../components/Log"
import { fail, messageError } from "../../core/Notification"
import { createPgAdmin, PgAdminButton } from "./PgAdmin"
import { createExtension } from "./Extension"
import { Profiles } from "./Profiles"

export function createPostgresModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "postgresql", moduleType: "dataBaseServer", label: { en: "PostgreSQL", zh: "PostgreSQL" },
    icon: "postgresql", asideIndex: 9, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("postgresql")
    const { list, provider } = serviceInstallationTable("postgresql", "PostgreSQL", client, current, {
      catalogSelection: true,
      switchVersion: client.startVersion, onError: messageError,
    })
    provider.keepColumns = true
    const extension = createExtension(client, current)
    provider.commandsFirst = true
    provider.rowActions = item => platform.os === "macos" ? [extension.action(item.bin)] : []
    const pgadmin = createPgAdmin(client, current)
    const catalogs = new PackageSources(platform.os, false, client, undefined, "availableVersion")
    const navigation = versionTabs(catalogs.options.length > 0)
    const packages = new CatalogOperations(sessions, catalogs, {
      module: "postgresql", label: "PostgreSQL", installed: list.refreshAfterChange,
      inlineBrew: true, portPresenceOnly: true,
    })
    const versions = {spacious: true, catalogs, operations: packages, homepage: {
      label: "PostgreSQL", url: "https://www.enterprisedb.com/downloads/postgres-postgresql-downloads",
    }}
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
      clearConfirmed: client.clearConfirmedLog,
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: { disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") },
    }, {
      configId: "postgresql-config-editor", logId: "postgresql-log", monacoLogLayout: true, language: "conf", logLabel: () => t("accessLog"),
    })
    const Config = document.config
    const tools = () => <>
      <If when={list.running()}><PgAdminButton panel={pgadmin} /></If>
      <Profiles client={client} bin={list.selected()} running={list.running()}
        disabled={list.serviceBusy() || document.busy() || document.dirty()}
        busy={profileBusy()} setBusy={profileBusy.set}
        afterChange={() => profileRevision.update(value => value + 1)} />
    </>
    const noSelection = async () => { throw new Error(t("notSelected")) }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager spacious="rows" showServiceStatus={false} provider={provider} tools={tools} onNavigate={navigation.choose} /> },
      { id: "versions", title: () => t("versions"), page: () => <VersionManager provider={versions} /> },
      { id: "config", title: () => t("config"), page: () =>
        <Each of={[profileRevision()]} key={value => value}>{() => <Config />}</Each> },
      { id: "logs", title: () => t("accessLog"), page: () =>
        <If when={!!list.current()} else={<LogView monacoLayout editorId="postgresql-log" label={t("accessLog")} missingFile
          read={noSelection} reveal={noSelection} clear={noSelection} fail={fail} />}>
          <Each of={[profileRevision()]} key={value => value}>{() => document.log()}</Each>
        </If> },
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <>
        <ModulePage id="postgresql-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />
        {extension.page()}
      </>,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => profileBusy() || list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => profileBusy() || list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: () => list.serviceInUse() || pgadmin.opening(),
      tick: () => { void list.refreshStatus(); void pgadmin.tick() },
      inUse: () => extension.active() || pgadmin.opening() || list.serviceInUse() || profileBusy() || document.busy() || packages.pending() || sessions.owns("postgresql"),
      dirty: document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { extension.dispose(); pgadmin.dispose(); packages.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
