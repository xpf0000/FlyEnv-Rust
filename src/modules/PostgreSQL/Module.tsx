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
import { fail } from "../../core/Notification"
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
    const { list, provider } = serviceInstallationTable("postgresql", "PostgreSQL", client, current, {switchVersion: client.startVersion})
    const extension = createExtension(client, current)
    if (platform.os === "macos") provider.rowActions = item => [extension.action(item.bin)]
    const pgadmin = createPgAdmin(client, current)
    const logKind = signal("postgresql")
    const catalogs = new PackageSources(platform.os, false, client)
    const navigation = versionTabs(catalogs.options.length > 0)
    const packages = new CatalogOperations(sessions, catalogs, {
      module: "postgresql", label: "PostgreSQL", installed: list.refreshAfterChange,
    })
    const versions = {catalogs, operations: packages, homepage: {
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
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: { disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") },
    }, {
      configId: "postgresql-config-editor", logId: "postgresql-log", language: "conf", logLabel: () => t("errorLog"),
    })
    const Config = document.config
    const tools = () => <><If when={list.running()}><PgAdminButton panel={pgadmin} /></If><Profiles client={client} bin={list.running() ? list.service()?.bin ?? "" : list.selected()} running={list.running()}
      disabled={list.serviceBusy() || document.busy() || document.dirty()} busy={profileBusy()} setBusy={profileBusy.set}
      afterChange={() => profileRevision.update(value => value + 1)} /></>
    const logs = [
      {id: "postgresql", title: () => t("errorLog"), page: () =>
        <Each of={[profileRevision()]} key={value => value}>{() => document.log()}</Each>},
      ...(["pgadmin-main", "pgadmin-stdout", "pgadmin-stderr"] as const).map(kind => ({
        id: kind, title: () => t("postgresql." + kind), page: () =>
          <LogView editorId={kind + "-log"} label={t("postgresql." + kind)}
            read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
            clear={cursor => {
              if (!cursor) throw new Error(t("reload"))
              return client.clearLog(kind, cursor.id)
            }} fail={fail} />,
      })),
    ]
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} tools={tools} onNavigate={navigation.choose} /> },
      { id: "versions", title: () => t("versions"), page: () => <VersionManager provider={versions} /> },
      { id: "config", title: () => t("config"), page: () =>
        <Each of={[profileRevision()]} key={value => value}>{() => <Config />}</Each> },
      { id: "logs", title: () => t("errorLog"), page: () =>
        <ModulePage id="postgresql-log-files" tabs={logs} selected={logKind()} onChange={logKind.set} /> },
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
        running: list.running,
        disabled: () => profileBusy() || list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => profileBusy() || list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: () => list.serviceInUse() || pgadmin.opening() || pgadmin.running() || pgadmin.stopping(),
      tick: () => { void list.refreshStatus(); void pgadmin.tick() },
      inUse: () => extension.active() || pgadmin.opening() || pgadmin.stopping() || list.serviceInUse() || profileBusy() || document.busy() || packages.pending() || sessions.owns("postgresql"),
      dirty: document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { extension.dispose(); pgadmin.dispose(); packages.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
