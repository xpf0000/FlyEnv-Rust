import { Image, openUrl, Text, View } from "nsh"
import { Button, Tooltip } from "nsh/base"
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

registerMessages("zincsearch", {
  cleanup: ["ZincSearch was removed. Some files remain.", "已移除 ZincSearch，仍有部分文件需要清理。"],
  empty: ["No Data", "暂无数据"],
  openWeb: ["Open ZincSearch UI", "打开 ZincSearch UI"],
})

export function createZincSearchModule() {
  return lazyService({
    typeFlag: "zincsearch", moduleType: "searchEngine",
    label: { en: "ZincSearch", zh: "ZincSearch" }, icon: "zincsearch",
    asideIcon: { size: 20 }, asideIndex: 4, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("zincsearch")
    const table = serviceInstallationTable("zincsearch", "ZincSearch", client, current, {
      switchVersion: bin => client.control("start", bin), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.keepColumns = true
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("zincsearch", "ZincSearch", client, table)
    const RemovalPrompt = removal.view
    const versions = {
      static: source,
      homepage: { label: "ZincSearch", url: "https://github.com/zincsearch/zincsearch/releases" },
    }
    const files = createDocuments(client, list.current, list.saveWithRestart(client.saveConfig))

    const hasRunningRow = () => {
      const service = provider.service?.status()
      return service?.state === "running" && list.installations().some(item => item.bin === service.bin)
    }
    const openWeb = async () => {
      const before = list.service()
      if (!before?.pid || !hasRunningRow() || list.serviceBusy()) return
      try {
        const url = await client.specific("webUrl", {})
        if (!url || !current() || !(await list.refreshStatus())) return
        const after = list.service()
        if (current() && hasRunningRow() && after?.bin === before.bin && after.pid === before.pid &&
            after.generation === before.generation) {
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
            <Text class="text-sm text-muted-foreground">{t("zincsearch.empty")}</Text>
          </View>}
          tools={() => <If when={hasRunningRow()}>
            <Button testID="zincsearch-web" class={button + " ml-1 h-[26px] w-9"}
              accessibilityLabel={t("zincsearch.openWeb")} onPress={() => void openWeb()}
              tooltip={<Tooltip placement="bottom" delay={600} class="rounded bg-foreground px-3 py-1.5">
                <Text class="text-xs text-card">ZincSearch UI</Text>
              </Tooltip>}>
              <Image src={icon("http")} class="ml-[10px] size-5 tint-[#01cc74]" />
            </Button>
          </If>} /> },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "logs", title: () => t("accessLog"), page: () => <files.Logs kind="start-out" /> },
      { id: "error-log", title: () => t("errorLog"), page: () => <files.Logs kind="start-error" /> },
    ]

    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="zincsearch-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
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
