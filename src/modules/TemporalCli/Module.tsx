import { Image, openUrl, Text, View } from "nsh"
import { Button } from "nsh/base"
import type { Installation } from "../../bridge"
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
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createDocuments } from "./Documents"
import type { Operations } from "./Wire"

registerMessages("temporalCli", {
  configNotFound: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
  empty: ["No Data", "暂无数据"],
  log: ["Log", "日志"],
  openWeb: ["Open Temporal CLI Web UI", "打开 Temporal CLI Web UI"],
})

export function createTemporalCliModule() {
  return lazyService({
    typeFlag: "temporal-cli", moduleType: "serviceGovernance",
    label: { en: "Temporal CLI", zh: "Temporal CLI" }, icon: "temporal",
    asideIcon: { size: 18 }, asideIndex: 51, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("temporal-cli")
    const table = serviceInstallationTable("temporal-cli", "Temporal CLI", client, current, {
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.keepColumns = true
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("temporal-cli", "Temporal-CLI", client, table, {
      prefix: "temporal", executable: "temporal",
    })
    const RemovalPrompt = removal.view
    const versions = {
      static: source,
      homepage: { label: "Temporal CLI", url: "https://github.com/temporalio/cli/releases" },
    }
    const selected = () => list.current()
    const files = createDocuments(client, selected, list.saveWithRestart(client.saveConfig))
    const hasRunningRow = () => list.running() &&
      list.installations().some(item => item.bin === list.service()?.bin)
    const openWeb = async () => {
      const before = list.service()
      if (!before?.pid || before.state !== "running") return
      try {
        const url = await client.specific("webUrl", {})
        if (!url || !current() || !(await list.refreshStatus())) return
        const after = list.service()
        if (current() && after?.state === "running" && after.pid === before.pid &&
          after.generation === before.generation) {
          // The original CLI link retains its normal state if the system declines the URL.
          await openUrl(url).catch(() => undefined)
        }
      } catch (error) {
        if (current()) fail(error)
      }
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{t("temporalCli.empty")}</Text>
          </View>}
          tools={() => <If when={hasRunningRow()}>
            <Button testID="temporal-cli-web" class={button + " ml-0.5 h-[26px] w-9"}
              accessibilityLabel={t("temporalCli.openWeb")} onPress={() => void openWeb()}>
              <Image src={icon("http")} class="ml-[10px] size-5 tint-[#01cc74]" />
            </Button>
          </If>} /> },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "logs", title: () => t("temporalCli.log"), page: files.Logs },
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="temporal-cli-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse,
      tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || files.busy() || source.busy() || source.active(),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
