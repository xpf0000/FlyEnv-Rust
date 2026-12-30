import { platform } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { Empty, confirm } from "../../components/UI"
import VersionManager from "../../components/VersionManager/Index"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"

registerMessages("etcd", {
  out: ["Log", "日志"], error: ["Error log", "错误日志"],
  cleanup: ["Etcd was removed. Some files remain.", "已移除 Etcd，仍有部分文件需要清理。"],
  reload: ["Reload this log before clearing it.", "请重新加载此日志后再清空。"],
})

export function createEtcdModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "etcd", moduleType: "serviceGovernance", label: { en: "Etcd", zh: "Etcd" },
    icon: "etcd", asideIndex: 3, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "check", "config", "logs", "versions", "packageCatalog"],
  }, current => {
    const client = new ModuleClient("etcd")
    const { list, provider, forgetRemoved } = serviceInstallationTable("etcd", "Etcd", client, current, {
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true,
    })
    const navigation = versionTabs(true)
    const catalogs = new PackageSources(platform.os, true, client, ["brew"])
    const {source, removal} = managedArchiveSource("etcd", "etcd", client, {list, provider, forgetRemoved})
    const RemovalPrompt = removal.view
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "etcd", label: "Etcd", installed: list.refreshAfterChange,
    })
    const versions = { catalogs, operations, static: source, homepage: {
      label: "etcd", url: "https://github.com/etcd-io/etcd/releases",
    } }
    const document = new DocumentController({
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig), fail,
      discard: () => confirm(t("reload"), t("discard")), saved: file => notify("saved", file.path),
    })
    const logs = (["out", "error"] as const).map(channel => ({
      id: channel, title: () => t("etcd." + channel), page: () =>
        <><If when={!list.current()}><Empty label={t("notSelected")} /></If>
        <Each of={list.current() ? [list.current()!] : []} key={row => row.bin + ":" + row.version}>
          {row => {
            const kind = channel + ":" + row().version + ":" + row().bin
            return <LogView editorId={"etcd-" + channel + "-log"} label={t("etcd." + channel)}
              read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
              clear={cursor => {
                if (!cursor || cursor.kind !== kind) throw new Error(t("etcd.reload"))
                return client.clearLog(kind, cursor.id)
              }} fail={fail} />
          }}
        </Each></>,
    }))
    const tabs = [
      {id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider}
        onNavigate={navigation.choose} />},
      {id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></>},
      {id: "config", title: () => t("config"), page: () =>
        <Configuration editorId="etcd-config-editor" language="ini" document={document}
          tools={client.configTools} check={{disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")}} />},
      ...logs,
    ]
    const scan = async () => {
      const result = await list.scan(false)
      if (result && current()) navigation.scanned(list.selected())
      return result
    }
    return {
      page: () => <ModulePage id="etcd-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {fetching: list.serviceBusy, running: list.running, disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService},
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || document.saving() || source.busy() || source.active() ||
        operations.pending() || sessions.owns("etcd"), dirty: document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() }, dispose: () => { removal.close(); source.dispose(); operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
