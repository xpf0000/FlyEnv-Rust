import { serviceTargets } from "../../core/Module/StartupTargets"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { platform, signal } from "nsh"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { versionTabs } from "../../components/VersionManager/Navigation"
import VersionManager from "../../components/VersionManager/Index"
import { DbGateButton, dbGateAddress } from "./DbGate"
import { WebPanel } from "../../core/WebPanel"
import { LogView } from "../../components/Log"
import { fail } from "../../core/Notification"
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

export function createMongoModule(sessions: TerminalSessions): ModuleDefinition {
  return lazyService({
    typeFlag: "mongodb", moduleType: "dataBaseServer", label: {en: "MongoDB", zh: "MongoDB"},
    icon: "mongodb", asideIndex: 8, isService: true, isTray: true,
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("mongodb")
    const { list, provider } = serviceInstallationTable("mongodb", "MongoDB", client, current)
    const dbGate = new WebPanel({
      open: async () => {
        const previous = list.service()?.pid
        const result = await client.specific("dbGateOpen", {})
        const status = await client.status()
        if (!previous || status.state !== "running" || status.pid !== previous)
          throw new Error(t("dbgate.ownerChanged"))
        return result
      },
      status: () => client.specific("dbGateStatus", {}),
    }, current, "dbgate", dbGateAddress)
    const files = new VersionDocuments({
      current: list.current, target: bin => client.specific("documentTarget", {bin}),
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig),
      tools: key => client.configToolsFor(key), log: client.readLog, clear: client.clearLog, reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: {disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")},
    }, {configId: "mongodb-config-editor", logId: "mongodb-log", language: "yaml", logLabel: () => t("accessLog")})
    const catalogs = new PackageSources(platform.os, false, client)
    const navigation = versionTabs(catalogs.options.length > 0)
    const packages = new CatalogOperations(sessions, catalogs, {module: "mongodb", label: "MongoDB", tap: "mongodb/brew", installed: list.refreshAfterChange})
    const versions = {catalogs, operations: packages, homepage: platform.os === "macos" ? {
      label: "MongoDB Community Server", url: "https://www.mongodb.com/try/download/community",
    } : undefined}
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    const log = signal("server")
    const logTabs = [
      {id:"server", title: () => t("accessLog"), page: files.log},
      ...["dbgate-start-out", "dbgate-start-error", "dbgate"].map(kind => ({
        id: kind, title: () => kind, page: () => <LogView editorId={"mongodb-" + kind} label={kind}
          read={cursor => client.readLog(kind,cursor)} reveal={() => client.revealLog(kind)}
          clear={() => client.clearLog(kind)} fail={fail} />,
      })),
    ]
    const tabs = [
      {id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} onVersions={catalogs.options.length ? () => navigation.choose("versions") : undefined}
        tools={() => <If when={list.running()}><DbGateButton panel={dbGate} /></If>} />},
      ...(catalogs.options.length ? [{id: "versions", title: () => t("versions"), page: () => <VersionManager provider={versions} />}] : []),
      {id: "config", title: () => t("config"), page: files.config},
      {id: "logs", title: () => t("accessLog"), page: () => <ModulePage id="mongodb-log-files" selected={log()} onChange={id => log.set(id)} tabs={logTabs} />},
    ]
    return {
      page: () => <ModulePage id="mongodb-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        running: list.running,
        disabled: () => list.serviceBusy() || (!list.running() && !list.selected()) || !list.service(),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, () => list.scan(false)),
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
