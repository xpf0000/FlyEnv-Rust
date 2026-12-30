import { Image, openUrl, reduceMotion, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { BackendError, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { button } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { messageError } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createDocuments } from "./Documents"
import type { Operations } from "./Wire"

registerMessages("clickhouse", {
  openPanel: ["Open CH-UI", "打开 CH-UI"],
  logs: ["Log", "日志"],
  portUnavailable: ["{name} cannot use port {port}", "{name} 无法使用端口 {port}"],
  exited: ["ClickHouse stopped unexpectedly", "ClickHouse 意外退出"],
  empty: ["No Data", "暂无数据"],
})

function report(error: unknown) {
  if (error instanceof BackendError && error.code === "port") {
    const match = /^(ClickHouse|CH-UI) port (\d+):/.exec(error.message)
    if (match) return messageError(t("clickhouse.portUnavailable", { name: match[1], port: match[2] }))
  }
  messageError(error)
}

export function createClickHouseModule() {
  return lazyService({
    typeFlag: "clickhouse", moduleType: "dataBaseServer", label: { en: "ClickHouse", zh: "ClickHouse" },
    icon: "clickhouse", asideIndex: 24, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("clickhouse")
    const table = serviceInstallationTable("clickhouse", "ClickHouse", client, current, {
      onError: report,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.keepColumns = true
    // Only a running generation can exit unexpectedly. Command failures
    // already went through onError, including failed replacement launches.
    const reportedExit = signal<number | null>(null)
    const status = provider.service?.status
    if (provider.service && status) provider.service.status = () => {
      const row = status()
      return row?.state === "error" && reportedExit() === list.service()?.generation
        ? { ...row, error: null } : row
    }
    const refresh = async () => {
      const previous = list.service()
      if (!await list.refreshStatus() || !current()) return false
      const state = list.service()
      if (previous?.state === "running" && state?.state === "error" && state.error &&
        previous.generation === state.generation && state.generation !== reportedExit() && !list.serviceBusy()) {
        reportedExit.set(state.generation)
        messageError(state.error, "clickhouse.exited")
      }
      return true
    }
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("clickhouse", "ClickHouse", client, table)
    const RemovalPrompt = removal.view
    const versions = { static: source, homepage: {
      label: "ClickHouse", url: "https://github.com/ClickHouse/ClickHouse/releases",
    } }
    const files = createDocuments(client, list.saveWithRestart(client.saveConfig))
    const opening = signal(false)
    const panelAvailable = () => list.running() &&
      list.installations().some(item => item.bin === list.service()?.bin)
    const open = async () => {
      const before = list.service()
      if (opening() || before?.state !== "running" || !before.pid || list.serviceBusy()) return
      opening.set(true)
      try {
        const url = await client.specific("openPanel", {})
        if (!current() || !(await refresh())) return
        const after = list.service()
        if (current() && after?.state === "running" && after.pid === before.pid &&
          after.generation === before.generation) await openUrl(url)
      } catch (error) {
        if (current()) report(error)
      } finally {
        opening.set(false)
      }
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{t("clickhouse.empty")}</Text>
          </View>}
          tools={() => <If when={panelAvailable()}>
            <Button testID="clickhouse-web" class={button + " ml-[10px] h-[26px] w-9"}
              accessibilityLabel={t("clickhouse.openPanel")} disabled={opening() || list.serviceBusy()}
              onPress={() => void open()}>
              <Image src={icon(opening() ? "icon_refresh" : "http")}
                class={"size-5 tint-success" + (opening() && !reduceMotion() ? " animate-spin" : "")} />
            </Button>
          </If>} /> },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "logs", title: () => t("clickhouse.logs"), page: files.Logs },
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="clickhouse-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void refresh() },
      inUse: () => list.serviceInUse() || files.busy() || opening() || source.busy() || source.active(),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
