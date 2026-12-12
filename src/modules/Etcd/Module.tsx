import { platform } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { managedRemoval } from "../../components/ServiceManager/ManagedRemoval"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { Empty, confirm } from "../../components/UI"
import VersionManager from "../../components/VersionManager/Index"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { StaticController } from "../../core/Module/ModuleStaticItem"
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
      switchVersion: bin => client.control("start", bin),
    })
    // A running member can outlive the installed file. Keep its PID and module stop
    // in the footer while installation-row actions stay bound to the scanned binary.
    const tableService = provider.service!
    tableService.status = () => {
      const owner = list.service()
      return owner?.state === "running" && owner.error ? { ...owner, bin: null } : owner
    }
    tableService.run = (action, bin) =>
      list.serviceAction(action, bin, action === "stop" && !!bin)
    const navigation = versionTabs(true)
    const catalogs = new PackageSources(platform.os, true, client, ["brew"])
    const removal = managedRemoval(client.openInstallation)
    const RemovalPrompt = removal.view
    const managed = (version: string) => list.installations().find(item =>
      item.source === "PoC" && item.version === version && item.bin === item.installDir + "/etcd" &&
      item.installDir.endsWith("/etcd/packages/etcd-" + version))
    const source = new StaticController({
      catalog: async () => (await client.catalog()).map(row => ({ ...row, name: "etcd-" + row.version })),
      watch: client.watchDownload, download: client.download, cancel: client.cancel,
      confirmUninstall: async (version, identity) => {
        const item = managed(version)
        if (!item) throw new Error(t("versionDelete.changed"))
        return removal.ask(item, provider.notes!.get(item.bin), async () => {
          const row = (await client.catalog()).find(candidate => candidate.version === version)
          return !!identity && row?.removalIdentity === identity
        })
      },
      uninstall: async args => {
        const item = managed(args.version)
        if (!item || list.serviceBusy() || !args.removalIdentity) throw new Error(t("versionDelete.changed"))
        // Rust verifies the confirmation snapshot before stopping and again before removal.
        const result = await client.uninstall(args).finally(() => list.refreshStatus())
        if (result.warning) notify("etcd.cleanup", result.warning, true)
        await forgetRemoved(item.bin).catch(fail)
      },
      refreshInstalled: list.refreshAfterChange,
      partial: version => notify("refreshIncomplete", undefined, true, { version }), fail,
    })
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
        onVersions={() => navigation.choose("versions")} />},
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
      service: {running: list.running, disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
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
