import { Image, openUrl, reduceMotion, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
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

registerMessages("temporal", {
  configNotFound: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
  empty: ["No Data", "暂无数据"],
  log: ["Log", "日志"],
  openWeb: ["Open Temporal Web UI", "打开 Temporal Web UI"],
})

export function createTemporalModule() {
  return lazyService({
    typeFlag: "temporal", moduleType: "serviceGovernance",
    label: { en: "Temporal", zh: "Temporal" }, icon: "temporal",
    asideIcon: { size: 18 }, asideIndex: 50, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("temporal")
    const table = serviceInstallationTable("temporal", "Temporal", client, current, {
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.keepColumns = true
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("temporal", "Temporal", client, table, {
      prefix: "temporal-server", executable: "temporal-server",
    })
    const RemovalPrompt = removal.view
    const versions = {
      static: source,
      homepage: { label: "Temporal", url: "https://github.com/temporalio/temporal/releases" },
    }
    const selected = () => list.current()
    const files = createDocuments(client, selected, list.saveWithRestart(client.saveConfig))

    // The module owns this request while its service page may be unmounted.
    const uiState = signal<"idle" | "loading" | "error">("idle")
    const opening = () => uiState() === "loading"
    const hasRunningRow = () => list.running() &&
      list.installations().some(item => item.bin === list.service()?.bin)
    const openWeb = async () => {
      const before = list.service()
      if (opening() || list.serviceBusy() || !before?.pid || before.state !== "running") return
      uiState.set("loading")
      try {
        const url = await client.specific("openPanel", {})
        if (current() && await list.refreshStatus()) {
          const after = list.service()
          if (current() && after?.state === "running" && after.pid === before.pid &&
            after.generation === before.generation) await openUrl(url)
        }
        uiState.set("idle")
      } catch (error) {
        uiState.set("error")
        if (current()) fail(error)
      }
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{t("temporal.empty")}</Text>
          </View>}
          tools={() => <If when={hasRunningRow()}>
            <View class="ml-0.5 h-11 justify-center">
              <Button testID="temporal-web"
                class="h-8 w-10 items-center justify-center rounded-md hover:bg-accent active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring"
                accessibilityLabel={t("temporal.openWeb")} disabled={opening() || list.serviceBusy()}
                busy={opening()} onPress={() => void openWeb()}>
                <Image src={icon(opening() ? "Loading" : "http")}
                  class={(opening() ? "size-[14px] " : "size-5 ") +
                    (uiState() === "error" ? "tint-[#f56c6c]" : "tint-[#01cc74]") +
                    (opening() && !reduceMotion() ? " animate-spin" : "")} />
              </Button>
            </View>
          </If>} /> },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "logs", title: () => t("temporal.log"), page: files.Logs },
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="temporal-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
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
      inUse: () => list.serviceInUse() || files.busy() || opening() || source.busy() || source.active(),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
