import { openUrl, signal, Text } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { confirm, faint, IconButton } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { DocumentController } from "../../core/Module/DocumentController"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"

registerMessages("typesense", {
  server: ["Server log", "服务日志"], access: ["Access log", "访问日志"],
  reload: ["Reload this log before clearing it.", "请重新加载该日志后再清空。"],
  keyHint: ["Keep <stored-api-key> to retain the private key. To rotate it, replace the marker and save. File exports omit the key.", "保留 <stored-api-key> 即可沿用密钥。替换该标记并保存可更换密钥。导出的文件会隐藏密钥。"],
  startup: ["Startup log", "启动日志"],
  downloads: ["Typesense downloads", "Typesense 下载"],
})
// Explicit file import and export use the private document's existing key.
const maskKeys = (text: string) => text.replace(/^([^\S\r\n]*api-key[^\S\r\n]*=)[^\r\n]*/gim, "$1 <stored-api-key>")

export function createTypesenseModule() {
  return lazyService({
    typeFlag: "typesense", moduleType: "searchEngine", label: {en: "Typesense", zh: "Typesense"},
    icon: "typesense", asideIndex: 3, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient("typesense")
    const {list, provider} = serviceInstallationTable("typesense", "Typesense", client, current, {
      switchVersion: bin => client.control("start", bin),
    })
    const tab = signal("service")
    const document = new DocumentController({
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig), fail,
      discard: () => confirm(t("reload"), t("discard")), saved: file => notify("saved", file.path),
    })
    const tools = {
      ...client.configTools,
      importFile: async () => {
        const text = await client.configTools.importFile()
        return text === null ? null : maskKeys(text)
      },
      exportFile: (name: string, text: string) => client.configTools.exportFile(name, maskKeys(text)),
    }
    const logs = (["server", "access", "startup"] as const).map(kind => ({
      id: kind, title: () => t("typesense." + kind), page: () =>
        <LogView editorId={"typesense-" + kind + "-log"} label={t("typesense." + kind)}
          read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
          clear={cursor => {
            if (!cursor) throw new Error(t("typesense.reload"))
            return client.clearLog(kind, cursor.id)
          }} fail={fail} />,
    }))
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} tools={() =>
          <IconButton id="typesense-downloads" name="http" label={t("typesense.downloads")}
            onPress={() => void openUrl("https://typesense.org/downloads").catch(fail)} />} />},
      {id: "config", title: () => t("config"), page: () =>
        <><Text class={"px-3 py-1 " + faint}>{t("typesense.keyHint")}</Text>
        <Configuration editorId="typesense-config-editor" language="ini" document={document} tools={tools}
          check={{disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")}} /></>},
      ...logs,
    ]
    const scan = () => list.scan(false)
    return {
      page: () => <ModulePage id="typesense-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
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
