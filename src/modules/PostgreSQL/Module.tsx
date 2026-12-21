import { platform, signal, View, windowSize } from "nsh"
import { Dialog, Sheet } from "nsh/base"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Action, confirm } from "../../components/UI"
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
      switchVersion: client.startVersion, onError: messageError,
    })
    provider.keepColumns = true
    const extension = createExtension(client, current)
    const dataBin = signal("")
    const diagnostics = signal(false)
    provider.commandsFirst = true
    provider.rowActions = item => platform.os === "macos" ? [extension.action(item.bin)] : []
    const pgadmin = createPgAdmin(client, current)
    const logKind = signal("pgadmin-main")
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
    const profile = (details: boolean) => <Profiles client={client} details={details} showDetails={() => dataBin.set(list.selected())}
      bin={details ? dataBin() : list.selected()} active={list.running() && dataBin() === list.service()?.bin}
      running={list.running()} disabled={list.serviceBusy() || document.busy() || document.dirty()}
      busy={profileBusy()} setBusy={profileBusy.set}
      afterChange={() => profileRevision.update(value => value + 1)} />
    const tools = () => <>
      <If when={list.running()}><PgAdminButton panel={pgadmin} diagnostics={() => diagnostics.set(true)} /></If>
      <Each of={[profileRevision()]} key={value => value}>{() => profile(false)}</Each>
    </>
    const logs = (["pgadmin-main", "pgadmin-stdout", "pgadmin-stderr"] as const).map(kind => ({
      id: kind, title: () => t("postgresql." + kind), page: () =>
        <LogView editorId={kind + "-log"} label={t("postgresql." + kind)}
          read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
          clear={cursor => client.clearConfirmedLog(kind, cursor)} fail={fail} />,
    }))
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
        <If when={!!dataBin()}>
          <Dialog open onOpenChange={open => { if (!open && !profileBusy()) dataBin.set("") }}
            accessibilityLabel={t("postgresqlData.data")} backdropClass="bg-overlay" class="rounded-lg bg-card p-5">
            <View class="gap-3" style={{width: Math.min(560, windowSize().width - 70)}}>
              {profile(true)}
              <If when={!list.running()}>
                <Action id="postgresql-panel-diagnostics" label={t("postgresql.diagnostics")}
                  disabled={profileBusy()} onPress={() => { dataBin.set(""); diagnostics.set(true) }} />
              </If>
              <Action id="postgresql-profile-close" label={t("close")} disabled={profileBusy()} onPress={() => dataBin.set("")} />
            </View>
          </Dialog>
        </If>
        <If when={diagnostics()}>
          <Sheet open side="right" accessibilityLabel={t("postgresql.diagnostics")}
            popupStyle={{width: Math.round(windowSize().width * .8)}} popupClass="bg-card" backdropClass="bg-overlay"
            onOpenChange={event => { if (!event.open) diagnostics.set(false) }}>
            <View class="flex-1 min-h-0 gap-3 p-3">
              <View class="flex-row justify-end gap-2">
                <If when={pgadmin.running() || pgadmin.opening()}>
                  <Action id="postgresql-pgadmin-stop" label={t("postgresql.stopPanel")}
                    disabled={pgadmin.stopping()} onPress={() => void pgadmin.stop()} />
                </If>
                <Action id="postgresql-diagnostics-close" label={t("close")} onPress={() => diagnostics.set(false)} />
              </View>
              <ModulePage id="postgresql-panel-logs" tabs={logs} selected={logKind()} onChange={logKind.set} />
            </View>
          </Sheet>
        </If>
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
