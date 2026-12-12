import { openUrl } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { confirm, IconButton } from "../../components/UI"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("qdrant", {
  out: ["Log", "日志"],
  error: ["Error Log", "错误日志"],
  dashboard: ["Open Qdrant dashboard", "打开 Qdrant 仪表盘"],
  missing: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
  cleanup: ["Qdrant was removed. Some files remain.", "已移除 Qdrant，仍有部分文件需要清理。"],
})

export function createQdrantModule() {
  return lazyService({
    typeFlag: "qdrant", moduleType: "dataBaseServer", label: { en: "Qdrant", zh: "Qdrant" },
    icon: "qdrant", asideIndex: 13, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("qdrant")
    const table = serviceInstallationTable("qdrant", "Qdrant", client, current, {
      switchVersion: bin => client.control("start", bin), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.versionLabelOnly = true
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("qdrant", "Qdrant", client, table)
    const RemovalPrompt = removal.view
    const versions = { static: source, homepage: {
      label: "Qdrant", url: "https://github.com/qdrant/qdrant/releases",
    } }
    const files = new VersionDocuments({
      current: list.current,
      target: async bin => ({ kind: bin, bin, logs: { out: "out", error: "error" } }),
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig),
      missingMessage: error => error instanceof BackendError && error.code === "missing" ? t("qdrant.missing") : undefined,
      tools: bin => client.configToolsFor(bin),
      log: client.readLog, clear: client.clearLog, clearConfirmed: client.clearConfirmedLog, reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
    }, {
      configId: "qdrant-config-editor", language: "yaml",
      documentation: "https://github.com/qdrant/qdrant/blob/master/config/config.yaml",
      logId: "qdrant-out-log", logLabel: () => t("qdrant.out"), logName: "out",
    })
    const member = () => {
      const status = list.service()
      return status?.state === "running" && !status.error && status.bin &&
        list.installations().some(item => item.bin === status.bin) ? status.bin : ""
    }
    const dashboard = async () => {
      const bin = member()
      const before = list.service()
      if (!bin || !before?.pid || list.serviceBusy()) return
      const url = await client.specific("dashboardUrl", { bin })
      if (!url || !current() || !(await list.refreshStatus())) return
      const after = list.service()
      if (current() && !list.serviceBusy() && member() === bin &&
        after?.generation === before.generation && after.pid === before.pid) await openUrl(url)
    }
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} onVersions={() => navigation.choose("versions")}
          tools={() => <If when={!!member()}>
            <IconButton id="qdrant-web" name="http" success size={20} label={t("qdrant.dashboard")}
              onPress={() => void dashboard().catch(fail)} />
          </If>} />},
      {id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></>},
      {id: "config", title: () => t("config"), page: files.config},
      {id: "out", title: () => t("qdrant.out"), page: files.log},
      {id: "error", title: () => t("qdrant.error"), page: () =>
        files.logPage("qdrant-error-log", () => t("qdrant.error"), "error")},
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="qdrant-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || files.busy() || source.busy() || source.active(),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
