// FlyEnv c39c72d plugins/opensearch/render/{Module.ts,aside.vue,Index.vue}.
import { Image, openUrl, platform, reduceMotion, Text, View } from "nsh"
import { Button } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { button, Glyph, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { lazyService } from "../../core/Module/LazyService"
import { ownedServiceControls } from "../../core/Module/OwnedServiceControls"
import { t } from "../../lang"
import { createDocuments } from "./Config"
import { createDashboards, runningVersion } from "./DashboardsPanel"
import { tr } from "./lang"
import type { Operations } from "./Wire"

export function createOpenSearchModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "opensearch", moduleType: "searchEngine",
    label: { en: "OpenSearch", zh: "OpenSearch" }, icon: "opensearch",
    asideIcon: { size: 18, contain: true }, asideIndex: 4,
    isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "packageCatalog", "terminal"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("opensearch")
    const { list, provider } = serviceInstallationTable("opensearch", "OpenSearch", client, current, {
      switchVersion: bin => client.control("start", bin), bindRowStop: true, selectFirst: true,
    })
    provider.keepColumns = true
    provider.versionLabelOnly = true
    const navigation = versionTabs(true)
    const catalogs = new PackageSources(platform.os, false, client, ["brew"])
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "opensearch", label: "OpenSearch", installed: list.refreshAfterChange,
    })
    const versions = { catalogs, operations, homepage: { label: "OpenSearch", url: "https://opensearch.org/downloads/" } }
    const files = createDocuments(client, list, list.saveWithRestart(client.saveConfig))
    const running = () => runningVersion(list.service(), list.installations(), list.serviceBusy())
    const dashboards = createDashboards(client, running, openUrl)
    function Dashboard() {
      const label = () => dashboards.progress() || tr("dashboards")
      return <If when={!!running()}>
        <Button testID="opensearch-dashboard" accessibilityLabel={label()} tooltip={<Tip text={label()} fileTool />}
          class={button + " ml-[10px] size-5"} disabled={dashboards.opening()} onPress={() => void dashboards.open()}>
          <If when={dashboards.opening()} else={<Glyph name="http" size={20} success />}>
            <Image src={icon("Loading")} class={"size-5 tint-success" + (reduceMotion() ? "" : " animate-spin")} />
          </If>
        </Button>
      </If>
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose} tools={Dashboard}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{tr("noData")}</Text>
          </View>} /> },
      { id: "versions", title: () => t("versions"), page: () => <VersionManager provider={versions} /> },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "logs", title: () => tr("log"), page: files.Logs },
    ]
    async function scan() {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    const controls = ownedServiceControls(list, scan)
    return {
      page: () => <ModulePage id="opensearch-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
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
