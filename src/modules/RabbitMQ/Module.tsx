import { openUrl, platform } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { IconButton, confirm } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { registerMessages, t } from "../../lang"
import { fail } from "../../core/Notification"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { versionTabs } from "../../components/VersionManager/Navigation"
import VersionManager from "../../components/VersionManager/Index"
import type { Operations } from "./Wire"

registerMessages("rabbitmq", {
  management: ["Open RabbitMQ management", "打开 RabbitMQ 管理页面"],
  logChanged: ["The log changed. Reload it before clearing.", "日志已更改，请重新加载后再清空。"],
  stopped: ["Start RabbitMQ to open management.", "请先启动 RabbitMQ 再打开管理页面。"],
  log: ["Log", "日志"],
})

export function createRabbitMQModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "rabbitmq", moduleType: "cacheAndQueue", label: { en: "RabbitMQ", zh: "RabbitMQ" },
    icon: "rabbitmq", asideIndex: 12, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("rabbitmq")
    const { list, provider } = serviceInstallationTable("rabbitmq", "RabbitMQ", client, current, { switchVersion: (bin, interactive) => client.control("start", bin, interactive) })
    const catalogs = new PackageSources(platform.os, false, client)
    const setup = new CatalogOperations(sessions, catalogs, {
      module: "rabbitmq", label: "RabbitMQ", installed: list.refreshAfterChange,
    })
    const operations = {
      loadBrew: () => setup.loadBrew(),
      setupBrew: (chinese: boolean) => setup.setupBrew(chinese),
      updates: setup.updates,
      portUpdates: setup.portUpdates,
      brewBusy: () => setup.brewBusy(),
      portBusy: () => setup.portBusy(),
    }
    const navigation = versionTabs(catalogs.options.length > 0)
    const openManagement = async () => {
      try {
        const selected = list.current()?.bin
        const url = await client.specific("webUrl", {})
        if (!current() || list.current()?.bin !== selected) return
        if (!url) throw new Error(t("rabbitmq.stopped"))
        await openUrl(url)
      } catch (error) { if (current()) fail(error) }
    }
    const documents = new VersionDocuments({
      current: list.current,
      target: async bin => {
        const target = await client.specific("documentTarget", { bin })
        return { kind: target.kind, logs: { broker: target.logKind } }
      },
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      tools: key => client.configToolsFor(key),
      log: client.readLog,
      clear: client.clearLog,
      clearConfirmed: (kind, cursor) => {
        if (!cursor || cursor.kind !== kind) throw new Error(t("rabbitmq.logChanged"))
        return client.clearLog(kind, cursor.id)
      },
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: { disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") },
    }, {
      configId: "rabbitmq-config-editor", logId: "rabbitmq-error-log", logName: "broker",
      logLabel: () => t("rabbitmq.log"),
    })
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} onNavigate={navigation.choose} tools={() =>
          <If when={list.running() && list.service()?.bin === list.current()?.bin}>
            <IconButton id="rabbitmq-management" name="http" size={20} label={t("rabbitmq.management")} onPress={() => void openManagement()} />
          </If>} /> },
      { id: "versions", title: () => t("versions"), page: () => <VersionManager provider={{catalogs, operations}} /> },
      { id: "config", title: () => t("config"), page: documents.config },
      { id: "logs", title: () => t("rabbitmq.log"), page: documents.log },
    ]
    const scan = async () => {
      const result = await list.scan(false)
      if (result && current()) navigation.scanned(list.selected())
      return result
    }
    return {
      page: () => <ModulePage id="rabbitmq-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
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
      inUse: () => list.serviceInUse() || documents.busy() || setup.pending(),
      dirty: documents.dirty,
      tick: () => { void list.refreshStatus() },
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { setup.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
