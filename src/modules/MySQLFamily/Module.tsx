import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { versionTabs } from "../../components/VersionManager/Navigation"
import VersionManager from "../../components/VersionManager/Index"
import type { JSX } from "nsh"
import type { InstalledController } from "../../core/Module/ModuleInstalledItem"
import type { DocumentController } from "../../core/Module/DocumentController"
import { Image, cleanup, platform, signal, Text } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { Button } from "nsh/base"
import phpMyAdmin from "../../../assets/icons/PhpMyAdmin.svg"
import { button, Tip, confirm } from "../../components/UI"
import { messageError, notify } from "../../core/Notification"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { registerMessages, t } from "../../lang"
import type { DocumentTarget, Operations } from "../../bridge/MySQLFamilyWire"

registerMessages("mysqlFamily", {
  socket: ["Unix socket ({series}) · {path}", "Unix 套接字（{series}） · {path}"],
  manage: ["Manage", "管理"],
  log: ["Log", "日志"],
  slow: ["Slow Log", "慢日志"],
  slowLog: ["Slow Query Log", "慢查询日志"],
})

const servers = [
  { typeFlag: "mysql", label: { en: "MySQL", zh: "MySQL" }, icon: "mysql", asideIndex: 6,
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"] },
  { typeFlag: "mariadb", label: { en: "MariaDB", zh: "MariaDB" }, icon: "mariadb", asideIndex: 7,
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"] },
] as const

type Family = (typeof servers)[number]["typeFlag"]
interface MysqlFeatures {
  MysqlCommon(p: {family: Family; document: DocumentController; setValid(value: boolean): void; version: string}): JSX.Element
  Manage(p: {family: Family; item: Installation; list: InstalledController<Installation>; close(): void; phpMyAdmin(): void; onBusy(value: boolean): void}): JSX.Element
  site(current: () => boolean, family: Family): {busy(): boolean; dialog(): JSX.Element; open(target?: {bin: string; generation: number}): void}
}

export function createSqlModules(sessions: TerminalSessions, features: MysqlFeatures) {
  return servers.map(server => createSqlModule(server, sessions, features))
}

function createSqlModule(server: (typeof servers)[number], sessions: TerminalSessions, features: MysqlFeatures) {
  const { MysqlCommon, Manage } = features
  const id = server.typeFlag, label = server.label.en
  return lazyService({
    ...server, moduleType: "dataBaseServer", isService: true, isTray: true, platforms: ["macOS", "Linux"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>(id)
    const mysql = id === "mysql"
    const { list, provider } = serviceInstallationTable(id, label, client, current, {
      catalogSelection: true,
      switchVersion: client.startVersion, onError: messageError,
    })
    const catalogs = new PackageSources(platform.os, false, client, undefined, "availableVersion")
    const packages = new CatalogOperations(sessions, catalogs, {
      module: id, label, installed: list.refreshAfterChange, portPresenceOnly: true, inlineBrew: true,
    })
    const navigation = versionTabs(!!catalogs.options.length)
    const managed = signal<Installation[]>([]), working = signal(false)
    const site = features.site(current, id)
    provider.rowActions = item => [{
      id: "mysql-manage", icon: "setup", label: t("mysqlFamily.manage"),
      disabled: working(), run: () => managed.set([item]),
    }]
    const target = (bin: string) => client.specific("documentTarget", { bin })
    const documents = new VersionDocuments({
      current: list.current,
      target: async bin => {
        const info = await target(bin)
        return { kind: info.kind, logs: { error: info.errorKind, slow: info.slowKind } }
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
      common: (document, setValid) =>
        <MysqlCommon family={id} document={document} setValid={setValid} version={list.current()?.version ?? ""} />,
      configId: id + "-config-editor",
      logId: id + "-error-log",
      logName: "error",
      language: "ini",
      logLabel: () => t("errorLog"),
    })
    const openSite = (bin?: string) => {
      const service = list.service()
      if (bin && service?.bin !== bin) {
        notify("mysqlSite.running")
        return
      }
      site.open(service?.state === "running" && service.bin
        ? {bin: service.bin, generation: service.generation} : undefined)
    }
    const socketOwner = () => {
      const service = list.service()
      return !mysql && service?.state === "running" && service.bin ? [{bin: service.bin, generation: service.generation}] : []
    }
    const tools = () => <>
      <Button testID="mysql-phpmyadmin" accessibilityLabel="phpMyAdmin"
        class={button + " size-8 ml-2"} tooltip={<Tip text="phpMyAdmin" fileTool />}
        disabled={site.busy()} onPress={() => openSite()}>
        <Image src={phpMyAdmin} class="size-[29px]" />
      </Button>
      <Each of={socketOwner()} key={owner => owner.generation}>
        {owner => <SocketDetails id={id} bin={owner().bin} read={target} />}
      </Each>
    </>
    const tabs = [
      { id: "service", title: () => t("service"), page: () => <ServiceManager spacious showServiceStatus={false} provider={provider} tools={tools} onNavigate={navigation.choose} /> },
      ...(catalogs.options.length ? [{ id: "versions", title: () => t("versions"), page: () =>
        <VersionManager provider={{ catalogs, operations: packages, homepage: mysql ? {
          label: "MySQL", url: "https://dev.mysql.com/downloads/mysql/",
        } : { label: "Mariadb", url: "https://mariadb.com/downloads/" } }} /> }] : []),
      { id: "config", title: () => t("config"), page: documents.config },
      { id: "error-log", title: () => t("mysqlFamily.log"), page: documents.log },
      { id: "slow-log", title: () => t("mysqlFamily.slow"), page: () =>
        documents.logPage(id + "-slow-log", () => t("mysqlFamily.slowLog"), "slow") },
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <>
        <ModulePage id={id + "-tabs"} tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />
        {site.dialog()}
        <Each of={managed()} key={item => item.bin}>
          {row => <Manage family={id} item={row()} list={list} close={() => managed.set([])}
            phpMyAdmin={() => { const bin = row().bin; managed.set([]); openSite(bin) }} onBusy={working.set} />}
        </Each>
      </>,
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
      inUse: () => list.serviceInUse() || documents.busy() || working() || site.busy() || packages.pending(),
      dirty: documents.dirty,
      tick: () => { void list.refreshStatus() },
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { packages?.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}

function SocketDetails(p: { id: string; bin: string; read(bin: string): Promise<DocumentTarget> }) {
  const label = signal("")
  const failed = signal(false)
  let mounted = true
  cleanup(() => { mounted = false })
  void p.read(p.bin).then(result => {
    if (mounted) label.set(t("mysqlFamily.socket", { series: result.series, path: result.socket }))
  }).catch(cause => {
    if (mounted) {
      label.set(String(cause))
      failed.set(true)
    }
  })
  return <If when={!!label()}>
    <Text testID={p.id + "-socket"} class={"select-text flex-1 min-w-0 text-xs " + (failed() ? "text-destructive" : "text-muted-foreground")}
      style={{ numberOfLines: 1, textOverflow: "ellipsis-middle" }}>{label()}</Text>
  </If>
}
