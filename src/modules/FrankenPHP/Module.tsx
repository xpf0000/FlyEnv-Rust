import { platform, signal, untracked, View } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { confirm, Segments } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, messageError, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"

registerMessages("frankenphp", { log: ["Log", "日志"], exited: ["FrankenPHP stopped unexpectedly", "FrankenPHP 意外退出"],
  cleanup: ["FrankenPHP was removed. Some files remain.", "已移除 FrankenPHP，仍有部分文件需要清理。"] })

export function createFrankenPhpModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "frankenphp", moduleType: "webServer", label: { en: "FrankenPHP", zh: "FrankenPHP" },
    icon: "frankenphp", asideIndex: 4, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "packageCatalog", ...(platform.os === "macos" ? ["versions" as const] : []),
      "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient("frankenphp")
    const table = serviceInstallationTable("frankenphp", "FrankenPHP", client, current, {
      selectFirst: true, bindRowStop: true, retryRestart: true, onError: messageError,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive),
    })
    const { list, provider } = table
    provider.componentColumns = ["PHP", "Caddy"].map(label => ({
      label, value: item => item.components?.[label.toLowerCase()] ?? "—",
    }))
    provider.keepColumns = true
    // The macOS extension slot supplies Open before the shared PATH and alias commands.
    if (platform.os === "macos") provider.rowActions = () => []
    // A failed command is already reported by the table. Several monitors can
    // await the same poll, so report an unexpected exit once per running PID.
    const exited = signal<number | null>(null)
    const refresh = list.refreshStatus
    list.refreshStatus = async () => {
      const before = list.service()
      if (!await refresh() || !current()) return false
      const after = list.service()
      if (before?.state === "running" && after?.state === "error" && after.error &&
          before.generation === after.generation && exited() !== after.generation && !list.serviceBusy()) {
        exited.set(after.generation)
        messageError(after.error, "frankenphp.exited")
      }
      return true
    }
    if (provider.service) {
      const status = provider.service.status
      provider.service.status = () => {
        const row = status()
        return row?.state === "error" && list.service()?.generation === exited() ? { ...row, error: null } : row
      }
    }
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("frankenphp", "FrankenPHP", client, table, { current, onError: messageError })
    const Removal = removal.view
    const catalogs = new PackageSources(platform.os, platform.os === "macos", client, ["brew"])
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "frankenphp", label: "FrankenPHP", tap: "dunglas/frankenphp", inlineBrew: true, installed: list.refreshAfterChange,
    })
    const versions = {
      catalogs, operations, static: platform.os === "macos" ? source : undefined,
      homepage: { label: "FrankenPHP", url: "https://github.com/php/frankenphp/releases" },
    }
    const stream = signal("out")
    const document = new DocumentController({
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig), fail,
      discard: () => confirm(t("reload"), t("discard")), saved: file => notify("saved", file.path),
    })
    function Config() {
      // The main file owns first-time initialization. Check its default copy
      // only after the read, including when returning to a clean editor.
      const opened = untracked(() => document.dirty() ? undefined : document.load())
      const tools = {
        ...client.configTools,
        defaults: async () => {
          await opened
          return client.configTools.defaults()
        },
        reloadDefault: client.configTools.defaults,
      }
      return <Configuration editorId="frankenphp-config-editor" language="conf" document={document} tools={tools} />
    }
    const channels = () => <View class="h-[61px] shrink-0 px-3 justify-center border-b border-border">
      <Segments id="frankenphp-log-channels" joined onCard value={stream()} onChange={stream.set} items={[
        { value: "out", title: t("frankenphp.log") }, { value: "error", title: t("errorLog") },
      ]} />
    </View>
    const logs = (channel: "out" | "error") =>
      <Each of={[list.current()?.version ?? ""]} key={value => value}>
        {version => <LogView monacoLayout header={channels()} editorId={"frankenphp-" + channel + "-log"}
          missingFile={!version()} label={version() ? "frankenphp-" + version() + "-start-" + channel + ".log" : t("missingLog")}
          read={cursor => client.readLog(channel + ":" + version(), cursor)}
          clear={cursor => client.clearLog(channel + ":" + version(), cursor?.id)}
          reveal={() => client.revealLog(channel + ":" + version())} fail={fail} />}
      </Each>
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose} /> },
      { id: "versions", title: () => t("versions"), page: () => <><VersionManager provider={versions} /><Removal /></> },
      { id: "config", title: () => t("config"), page: Config },
      { id: "logs", title: () => t("frankenphp.log"), page: () => <>
        <Each of={[stream()]} key={value => value}>{channel =>
          logs(channel() === "error" ? "error" : "out")
        }</Each>
      </> },
    ]
    const scan = async () => {
      const result = await list.scan(false)
      if (result && current()) navigation.scanned(list.selected())
      return result
    }
    return {
      page: () => <ModulePage id="frankenphp-tabs" tabs={tabs} selected={navigation.tab()} onChange={id => {
        if (id === "logs" && navigation.tab() !== id) stream.set("out")
        navigation.choose(id)
      }} />,
      service: {
        fetching: list.serviceBusy,
        installed: () => !!list.installations().length,
        running: list.running, disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan), monitor: list.serviceInUse,
      inUse: () => list.serviceInUse() || document.saving() || operations.pending() || sessions.owns("frankenphp") || source.busy() || source.active(), dirty: document.dirty,
      tick: () => { void list.refreshStatus() }, refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { operations.dispose(); catalogs.dispose(); removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
