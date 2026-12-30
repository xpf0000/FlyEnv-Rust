import { openUrl, platform, signal, View } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { confirm, Empty, IconButton, Segments } from "../../components/UI"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { locale, registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("rnacos", {
  out: ["Log", "日志"],
  error: ["Error Log", "错误日志"],
  console: ["Open R-Nacos console", "打开 R-Nacos 控制台"],
  cleanup: ["R-Nacos was removed. Some files remain.", "已移除 R-Nacos，仍有部分文件需要清理。"],
})

export function createRnacosModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "rnacos", moduleType: "serviceGovernance", label: { en: "R-Nacos", zh: "R-Nacos" },
    icon: "rnacos", asideIndex: 4, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions", "packageCatalog"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("rnacos")
    const table = serviceInstallationTable("rnacos", "R-Nacos", client, current, {
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.versionLabelOnly = true
    const navigation = versionTabs(true)
    const catalogs = new PackageSources(platform.os, true, client, ["brew"])
    const { source, removal } = managedArchiveSource("rnacos", "R-Nacos", client, table)
    const RemovalPrompt = removal.view
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "rnacos", label: "R-Nacos", tap: "r-nacos/r-nacos", installed: list.refreshAfterChange,
    })
    const versions = { catalogs, operations, static: source, homepage: {
      label: "R-Nacos", url: "https://github.com/r-nacos/r-nacos/releases",
    } }
    const language = () => locale() === "zh-CN" ? "zh" : "en"
    const document = new DocumentController({
      read: () => client.readConfig(language()), save: list.saveWithRestart(client.saveConfig), fail,
      discard: () => confirm(t("reload"), t("discard")), saved: file => notify("saved", file.path),
    })
    const member = () => {
      const status = list.service()
      return status?.state === "running" && !status.error && status.bin &&
        list.installations().some(item => item.bin === status.bin) ? status.bin : ""
    }
    const openConsole = async () => {
      const bin = member()
      const before = list.service()
      if (!bin || !before?.pid || list.serviceBusy()) return
      const url = await client.specific("consoleUrl", { bin })
      if (!current() || !(await list.refreshStatus())) return
      const after = list.service()
      if (current() && !list.serviceBusy() && member() === bin &&
        after?.generation === before.generation && after.pid === before.pid) await openUrl(url)
    }
    const logs = () => {
      const stream = signal("out")
      return <View class="flex-1 min-h-0 gap-2">
        <Segments id="rnacos-log-stream" value={stream()} onChange={stream.set}
          items={["out", "error"].map(value => ({ value, title: t("rnacos." + value) }))} />
        <If when={!list.current()}><Empty label={t("notSelected")} /></If>
        <Each of={list.current() ? [stream()] : []} key={channel => JSON.stringify([channel, list.current()?.bin, list.current()?.version])}>
          {channel => {
            const kind = channel()
            return <LogView editorId={"rnacos-" + kind + "-log"} label={t("rnacos." + kind)}
              read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
              clear={cursor => client.clearConfirmedLog(kind, cursor)} fail={fail} />
          }}
        </Each>
      </View>
    }
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} onNavigate={navigation.choose}
          tools={() => <If when={!!member()}>
            <IconButton id="rnacos-web" name="http" success size={20} label={t("rnacos.console")}
              onPress={() => void openConsole().catch(fail)} />
          </If>} />},
      {id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></>},
      {id: "config", title: () => t("config"), page: () =>
        <Configuration editorId="rnacos-config-editor" language="ini" document={document}
          documentation="https://r-nacos.github.io/docs/env_config/" tools={client.configToolsFor(language())} />},
      {id: "logs", title: () => t("rnacos.out"), page: logs},
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="rnacos-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || document.saving() || source.busy() || source.active() ||
        operations.pending() || sessions.owns("rnacos"), dirty: document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
