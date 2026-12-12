import { View } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { Action, Empty, confirm, panel } from "../../components/UI"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"

registerMessages("etcd", {
  out: ["Log", "日志"], error: ["Error log", "错误日志"],
  installed: ["Manage installed versions", "管理已安装版本"],
  local: ["Choose a local etcd installation to run.", "选择已安装的 etcd 版本以启动服务。"],
  reload: ["Reload this log before clearing it.", "请重新加载此日志后再清空。"],
})

export function createEtcdModule() {
  return lazyService({
    typeFlag: "etcd", moduleType: "serviceGovernance", label: { en: "Etcd", zh: "Etcd" },
    icon: "etcd", asideIndex: 3, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient("etcd")
    const { list, provider } = serviceInstallationTable("etcd", "Etcd", client, current, {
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
        <View class={panel}><Empty label={t("etcd.local")} action={<Action label={t("etcd.installed")}
          onPress={() => navigation.choose("service")} />} /></View>},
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
      inUse: () => list.serviceInUse() || document.saving(), dirty: document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() }, dispose: list.invalidate,
    }
  })
}
