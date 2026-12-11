import { cleanup, signal, Text } from "nsh"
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
import type { DocumentTarget, Operations } from "../../bridge/MySQLFamilyWire"

registerMessages("mysqlFamily", {
  slowLog: ["Slow Query Log", "慢查询日志"],
  socket: ["Unix socket ({series}) · {path}", "Unix 套接字（{series}） · {path}"],
})

const servers = [
  { typeFlag: "mysql", label: { en: "MySQL", zh: "MySQL" }, icon: "mysql", asideIndex: 6,
    capabilities: ["installations", "service", "check", "config", "logs"] },
  { typeFlag: "mariadb", label: { en: "MariaDB", zh: "MariaDB" }, icon: "mariadb", asideIndex: 7,
    capabilities: ["installations", "service", "check", "config", "logs"] },
] as const

export function createSqlModules() {
  return servers.map(createSqlModule)
}

function createSqlModule(server: (typeof servers)[number]) {
  const id = server.typeFlag, label = server.label.en
  return lazyService({
    ...server, moduleType: "dataBaseServer", isService: true, isTray: true, platforms: ["macOS", "Linux"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>(id)
    const { list, provider } = serviceInstallationTable(id, label, client, current, {switchVersion: client.startVersion})
    const tab = signal("service")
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
      configId: id + "-config-editor",
      logId: id + "-error-log",
      logName: "error",
      language: "ini",
      logLabel: () => t("errorLog"),
    })
    const socketOwner = () => {
      const bin = list.running() ? list.service()?.bin : undefined
      return bin ? [bin] : []
    }
    const tools = () => <Each of={socketOwner()} key={bin => bin}>
      {bin => <SocketDetails id={id} bin={bin()} read={target} />}
    </Each>
    const tabs = [
      { id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} tools={tools} /> },
      { id: "config", title: () => t("config"), page: documents.config },
      { id: "error-log", title: () => t("errorLog"), page: documents.log },
      { id: "slow-log", title: () => t("mysqlFamily.slowLog"), page: () =>
        documents.logPage(id + "-slow-log", () => t("mysqlFamily.slowLog"), "slow") },
    ]
    const scan = () => list.scan(false)
    return {
      page: () => <ModulePage id={id + "-tabs"} tabs={tabs} selected={tab()} onChange={tab.set} />,
      service: {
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
