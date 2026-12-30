import { serviceTargets } from "../../core/Module/StartupTargets"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { platform } from "nsh"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { versionTabs } from "../../components/VersionManager/Navigation"
import VersionManager from "../../components/VersionManager/Index"
import { DbGateButton, createDbGate } from "./DbGate"
import { LogView } from "../../components/Log"
import { fail, messageError } from "../../core/Notification"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import { confirm } from "../../components/UI/index"
import type { ModuleDefinition } from "../../core/AppModules"
import { lazyService } from "../../core/Module/LazyService"
import { t } from "../../lang/index"
import type { Operations } from "./Wire"

export function createMongoModule(sessions: TerminalSessions, resolveNode: (current: () => boolean) => Promise<boolean>): ModuleDefinition {
  return lazyService({
    typeFlag: "mongodb", moduleType: "dataBaseServer", label: {en: "MongoDB", zh: "MongoDB"},
    icon: "mongodb", asideIndex: 8, isService: true, isTray: true,
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("mongodb")
    const { list, provider } = serviceInstallationTable("mongodb", "MongoDB", client, current, {switchVersion: client.startVersion, bindRowStop: true, selectFirst: true, onError: messageError})
    provider.keepColumns = true
    provider.commandsFirst = true
    provider.rowActions = () => []
    const dbGate = createDbGate(client, current, () => list.service()?.pid)
    const files = new VersionDocuments({
      refreshOnOpen: true, current: list.current, target: bin => client.specific("documentTarget", {bin}),
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig),
      tools: key => client.configToolsFor(key), log: client.readLog, clear: client.clearLog, clearConfirmed: client.clearConfirmedLog, reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
    }, {fileCard: true, configId: "mongodb-config-editor", logId: "mongodb-log", monacoLogLayout: true, language: "yaml", logLabel: () => t("accessLog")})
    const catalogs = new PackageSources(platform.os, false, client, undefined, "availableVersion")
    const navigation = versionTabs(catalogs.options.length > 0)
    const packages = new CatalogOperations(sessions, catalogs, {module: "mongodb", label: "MongoDB", tap: "mongodb/brew", inlineBrew: true, showFormulaNames: true, portPresenceOnly: true, installed: list.refreshAfterChange})
    const versions = {catalogs, operations: packages, homepage: platform.os === "macos" ? {
      label: "Mongodb", url: "https://www.mongodb.com/try/download/community",
    } : undefined}
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    const ServerLog = files.log
    const noSelection = async () => { throw new Error(t("notSelected")) }
    const tabs = [
      {id: "service", title: () => t("service"), page: () => <ServiceManager showServiceStatus={false} provider={provider} onNavigate={catalogs.options.length ? navigation.choose : undefined}
        tools={() => <If when={list.running()}><DbGateButton panel={dbGate} resolveNode={resolveNode} /></If>} />},
      ...(catalogs.options.length ? [{id: "versions", title: () => t("versions"), page: () => <VersionManager provider={versions} />}] : []),
      {id: "config", title: () => t("config"), page: files.config},
      {id: "logs", title: () => t("accessLog"), page: () => <If when={!!list.current()} else={
        <LogView monacoLayout editorId="mongodb-log" label={t("accessLog")} missingFile
          read={noSelection} reveal={noSelection} clear={noSelection} fail={fail} />
      }>
        <ServerLog />
      </If>},
    ]
    return {
      page: () => <ModulePage id="mongodb-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || (!list.running() && !list.selected()) || !list.service(),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, () => list.scan(false), {switchVersion: true}),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: () => list.serviceInUse() || dbGate.opening(),
      inUse: () => list.serviceInUse() || dbGate.opening() || files.busy() || packages.pending() || sessions.owns("mongodb"),
      dirty: files.dirty,
      tick: () => { void list.refreshStatus(); void dbGate.tick() },
      refreshInstalled: () => void list.refreshAfterChange(),
      dispose: () => { packages.dispose(); catalogs.dispose(); dbGate.dispose(); list.invalidate() },
    }
  })
}
