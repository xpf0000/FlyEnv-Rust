import { DocumentColors, iniColors } from "../../components/Log/DocumentColors"
import { yamlColors } from "./Yaml"
// FlyEnv c39c72d plugins/opensearch/render/{Module.ts,aside.vue,Index.vue}.
import { Image, openUrl, platform, reduceMotion, Text, View } from "nsh"
import { Button } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { button, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager, { versionQueryMessages } from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { lazyService } from "../../core/Module/LazyService"
import { ownedServiceControls } from "../../core/Module/OwnedServiceControls"
import { messageError } from "../../core/Notification"
import { t } from "../../lang"
import { createDocuments } from "./Config"
import { createDashboards, runningVersion } from "./DashboardsPanel"
import { tr } from "./lang"
import type { Operations } from "./Wire"

export function createOpenSearchModule(sessions: TerminalSessions) {
  return lazyService({
    loadingReason: "sidebarSwitch.loading",
    sidebarColors: true,
    typeFlag: "opensearch", moduleType: "searchEngine",
    label: { en: "OpenSearch", zh: "OpenSearch" }, icon: "opensearch",
    asideIcon: { size: 18, contain: true, expandedEndPadding: 8 }, asideIndex: 4,
    isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "packageCatalog", "terminal"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("opensearch")
    const navigation = versionTabs(true, "pageEntry")
    const { list, provider, savedSelection } = serviceInstallationTable("opensearch", "OpenSearch", client, current, {
      catalogSelection: true, versionedNotes: true, showHidden: true, selectAfterStop: true, onSelectionLoaded: navigation.scanned, onError: messageError,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true, restartEachSave: true,
    })
    provider.keepColumns = true
    provider.issueDetails = { neutralPath: false }
    provider.pathOverflow = true
    provider.versionLabelOnly = true
    provider.announceSelection = platform.os === "macos"
    provider.commandsFirst = true
    provider.rowActions = () => []
    const catalogs = new PackageSources(platform.os, false, client, ["brew"])
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "opensearch", label: "OpenSearch", installed: list.refreshAfterChange,
    })
    const versions = {
      catalogs, operations, insetBrewLibrary: true, queryMessages: versionQueryMessages, copyMessage: "versionTable.copySuccess",
      homepage: { label: "OpenSearch", url: "https://opensearch.org/downloads/" },
    }
    const files = createDocuments(client, list, list.saveWithRestart(client.saveConfig))
    const running = () => runningVersion(list.service(), list.installations(), list.serviceBusy())
    const dashboards = createDashboards(client, running, openUrl)
    function Dashboard() {
      const label = () => dashboards.progress() || tr("dashboards")
      return <If when={!!running()}>
        <Button testID="opensearch-dashboard" accessibilityLabel={label()} tooltip={<Tip text={label()} fileTool />}
          class={button + " ml-1 h-[26px] w-9"} disabled={dashboards.opening()} onPress={() => void dashboards.open()}>
          <If when={dashboards.opening()} else={<Image src={icon("http")} class="ml-[10px] size-5 tint-[#01cc74]" />}>
            <Image src={icon("Loading")} class={"ml-[10px] size-5 tint-[#01cc74]" + (reduceMotion() ? "" : " animate-spin")} />
          </If>
        </Button>
      </If>
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} headerHeight={59} inlineMenu showServiceStatus={false} onNavigate={navigation.choose} tools={Dashboard}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{tr("noData")}</Text>
          </View>} /> },
      { id: "versions", title: () => t("versions"), page: () => <VersionManager provider={versions} headerHeight={59} /> },
      { id: "config", title: () => t("config"), page: files.Config, clipShadow: true },
      { id: "logs", title: () => tr("log"), page: files.Logs },
    ]
    const scan = () => list.scan(false)
    const controls = ownedServiceControls(list, scan, {
      switchVersion: true, selectOnStart: true, sidebarReasons: true, hideRunningWhileBusy: true,
      unrecognized: { candidate: true, message: () => t("serviceTable.versionNotFound") },
    })
    return {
      page: () => {
        navigation.enter(savedSelection)
        return <DocumentColors.Provider value={{ ini: iniColors, yaml: yamlColors }}>
          <ModulePage elevated id="opensearch-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />
        </DocumentColors.Provider>
      },
      ...controls,
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      tick: () => { void list.refreshStatus() },
      dirty: files.dirty,
      inUse: () => controls.monitor() || dashboards.opening() || files.busy() || operations.pending() || sessions.owns("opensearch"),
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { dashboards.dispose(); files.dispose(); operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
