import { signal, View } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { confirm, Empty, panel, Segments } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"

registerMessages("frankenphp", { log: ["Log", "日志"], output: ["Output Log", "输出日志"] })

export function createFrankenPhpModule() {
  return lazyService({
    typeFlag: "frankenphp", moduleType: "webServer", label: { en: "FrankenPHP", zh: "FrankenPHP" },
    icon: "frankenphp", asideIndex: 4, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient("frankenphp")
    const { list, provider } = serviceInstallationTable("frankenphp", "FrankenPHP", client, current, {
      switchVersion: bin => client.control("start", bin),
    })
    provider.componentColumns = ["PHP", "Caddy"].map(label => ({
      label, value: item => item.components?.[label.toLowerCase()] ?? "—",
    }))
    const tab = signal("service")
    const stream = signal("out")
    const document = new DocumentController({
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig), fail,
      discard: () => confirm(t("reload"), t("discard")), saved: file => notify("saved", file.path),
    })
    const version = () => list.current()?.version
    const logs = (stream: "out" | "error") =>
      <If when={!!version()} else={<View class={panel}><Empty label={t("notSelected")} /></View>}>
        <Each of={version() ? [version()!] : []} key={value => value}>
          {v => <LogView editorId={"frankenphp-" + stream + "-log"} label={"frankenphp-" + v() + "-start-" + stream + ".log"}
            read={cursor => client.readLog(stream + ":" + v(), cursor)}
            clear={() => client.clearLog(stream + ":" + v())}
            reveal={() => client.revealLog(stream + ":" + v())} fail={fail} />}
        </Each>
      </If>
    const tabs = [
      { id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} /> },
      { id: "config", title: () => t("config"), page: () =>
        <Configuration editorId="frankenphp-config-editor" language="conf" document={document} tools={client.configTools}
          check={{ disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") }} /> },
      { id: "logs", title: () => t("frankenphp.log"), page: () => <>
        <Segments id="frankenphp-log-channels" value={stream()} onChange={stream.set} items={[
          { value: "out", title: t("frankenphp.output") }, { value: "error", title: t("errorLog") },
        ]} />
        <Each of={[stream()]} key={value => value}>{channel =>
          logs(channel() === "error" ? "error" : "out")
        }</Each>
      </> },
    ]
    const scan = () => list.scan(false)
    return {
      page: () => <ModulePage id="frankenphp-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      service: {
        running: list.running, disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan), monitor: list.serviceInUse,
      inUse: () => list.serviceInUse() || document.saving(), dirty: document.dirty,
      tick: () => { void list.refreshStatus() }, refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: list.invalidate,
    }
  })
}
