import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { platform, Image, openUrl, Text, View } from "nsh"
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
import { ownedServiceControls } from "../../core/Module/OwnedServiceControls"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createDocuments } from "./Documents"
import type { Operations } from "./Wire"

registerMessages("cliproxyapi", {
  log: ["Log", "日志"],
  cleanup: ["CLIProxyAPI was removed. Some files remain.", "已移除 CLIProxyAPI，仍有部分文件需要清理。"],
  empty: ["No Data", "暂无数据"],
  openWeb: ["Open CLIProxyAPI UI", "打开 CLIProxyAPI UI"],
})

export function createCliProxyAPIModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "cliproxyapi", moduleType: "ai",
    label: { en: "CLIProxyAPI", zh: "CLIProxyAPI" }, icon: "cliproxyapi",
    asideIcon: { size: 22, contain: true }, asideIndex: 1, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions", "packageCatalog"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("cliproxyapi")
    const table = serviceInstallationTable("cliproxyapi", "CLIProxyAPI", client, current, {
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.keepColumns = true
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("cliproxyapi", "CLIProxyAPI", client, table, {
      prefix: "cliproxyapi", executable: "cli-proxy-api",
    })
    const RemovalPrompt = removal.view
    const catalogs = new PackageSources(platform.os, true, client, ["brew"])
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "cliproxyapi", label: "CLIProxyAPI", installed: list.refreshAfterChange,
    })
    const versions = {
      catalogs, operations,
      static: source,
      homepage: { label: "CLIProxyAPI", url: "https://github.com/router-for-me/CLIProxyAPI/releases" },
    }
    const files = createDocuments(client, list.current, list.saveWithRestart(client.saveConfig))

    const hasRunningRow = () => {
      const service = provider.service?.status()
      return service?.state === "running" && !service.error && list.installations().some(item => item.bin === service.bin)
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
            <Text class="text-sm text-muted-foreground">{t("cliproxyapi.empty")}</Text>
          </View>}
          tools={() => <If when={hasRunningRow()}>
            <Button testID="cliproxyapi-web" class={button + " ml-1 h-[26px] w-[26px]"}
              accessibilityLabel={t("cliproxyapi.openWeb")} onPress={() => void openWeb()}>
              <Image src={icon("http")} class="size-5 tint-[#01cc74]" />
            </Button>
          </If>} /> },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "env", title: () => t("env"), page: files.Env },
      { id: "logs", title: () => t("cliproxyapi.log"), page: files.Logs },
    ]

    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    const controls = ownedServiceControls(list, scan)
    return {
      page: () => <ModulePage id="cliproxyapi-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      ...controls,
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      tick: () => { void list.refreshStatus() },
      inUse: () => controls.monitor() || files.busy() || source.busy() || source.active() || operations.pending() || sessions.owns("cliproxyapi"),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
