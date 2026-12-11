import { cleanup, openUrl, signal, Text, View } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import { Action, confirm, Empty, IconButton } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { DocumentController } from "../../core/Module/DocumentController"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Installation } from "../../bridge"
import type { DocumentTarget, Operations } from "./Wire"

registerMessages("meilisearch", { openWeb: ["Open Meilisearch", "打开 Meilisearch"],
  directory: ["Working directory", "工作目录"], log: ["Log", "日志"],
  logChanged: ["Reload the Meilisearch log before clearing it.", "请重新加载 Meilisearch 日志后再清空。"],
  stopped: ["Start Meilisearch to open its web interface.", "请先启动 Meilisearch 再打开网页。"] })

export function createMeilisearchModule() {
  return lazyService({
    typeFlag: "meilisearch", moduleType: "searchEngine", label: {en: "Meilisearch", zh: "Meilisearch"},
    icon: "meilisearch", asideIndex: 13, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("meilisearch")
    const {list, provider} = serviceInstallationTable("meilisearch", "Meilisearch", client, current, {
      switchVersion: bin => client.control("start", bin),
    })
    const tab = signal("service")
    const document = new DocumentController({
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig), fail,
      discard: () => confirm(t("reload"), t("discard")), saved: file => notify("saved", file.path),
    })
    const openWeb = async () => {
      try {
        const url = await client.specific("webUrl", {})
        if (!current()) return
        if (!url) throw new Error(t("meilisearch.stopped"))
        await openUrl(url)
      } catch (error) { if (current()) fail(error) }
    }
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <View class="flex-1">
          <If when={!!list.current()}><Each of={list.current() ? [list.current()!] : []} key={v => v.bin}>
            {row => <SelectedDocument client={client} bin={row().bin} directory />}
          </Each></If>
          <ServiceManager provider={provider} tools={() =>
          <If when={list.running()}><IconButton name="http" id="meilisearch-open-web" label={t("meilisearch.openWeb")}
            onPress={() => void openWeb()} /></If>} />
        </View>},
      {id: "config", title: () => t("config"), page: () =>
        <Configuration editorId="meilisearch-config-editor" language="toml" document={document} tools={client.configTools}
          check={{disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")}} />},
      {id: "logs", title: () => t("meilisearch.log"), page: () =>
        <If when={!!list.current()} else={<Empty label={t("notSelected")} />}>
          <Each of={list.current() ? [list.current()!] : []} key={v => v.bin}>
            {row => <SelectedDocument client={client} bin={row().bin} />}
          </Each>
        </If>},
    ]
    const scan = () => list.scan(false)
    return {
      page: () => <ModulePage id="meilisearch-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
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


function SelectedDocument(p: {client: ModuleClient<Installation, Operations>; bin: string; directory?: boolean}) {
  const target = signal<DocumentTarget | null>(null)
  const error = signal("")
  let open = true
  cleanup(() => { open = false })
  const load = async () => {
    error.set("")
    try {
      const value = await p.client.specific("documentTarget", {bin: p.bin})
      if (open) target.set(value)
    } catch (cause) {
      if (open) error.set(String(cause))
    }
  }
  void load()
  if (p.directory) {
    return <View class="px-4 py-2">
      <Text testID="meilisearch-directory" class="select-text text-xs text-muted-foreground"
        style={{numberOfLines: 1, textOverflow: "ellipsis-middle"}}>
        {error() || (target() ? t("meilisearch.directory") + " · " + target()!.directory : t("loading"))}
      </Text>
      <If when={!!error()}><Action label={t("retry")} onPress={() => void load()} /></If>
    </View>
  }
  return <If when={!!target()} else={<Empty label={error() || t("loading")} action={
    <If when={!!error()}><Action label={t("retry")} onPress={() => void load()} /></If>} />}>
    <LogView editorId="meilisearch-log" label="Meilisearch" read={cursor => p.client.readLog(target()!.stderrKind, cursor)}
      reveal={() => p.client.revealLog(target()!.stderrKind)} clear={cursor => {
        if (!cursor) throw new Error(t("meilisearch.logChanged"))
        return p.client.clearLog(target()!.stderrKind, cursor.id)
      }} fail={fail} />
  </If>
}
