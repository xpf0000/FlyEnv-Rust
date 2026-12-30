import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { platform, Text, View } from "nsh"
import { createModels } from "./Models"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { ownedServiceControls } from "../../core/Module/OwnedServiceControls"
import { registerMessages, t } from "../../lang"
import { createDocuments } from "./Documents"
import type { Operations } from "./Wire"

registerMessages("ollama", {
  log: ["Log", "日志"],
  cleanup: ["Ollama was removed. Some files remain.", "已移除 Ollama，仍有部分文件需要清理。"],
  empty: ["No Data", "暂无数据"],
  confirm: ["OK", "确定"],
  models: ["Models", "模型"],
})

export function createOllamaModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "ollama", moduleType: "ai",
    label: { en: "Ollama", zh: "Ollama" }, icon: "ollama",
    asideIcon: { size: 28 }, asideIndex: 13, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions", "packageCatalog", "terminal"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("ollama")
    const table = serviceInstallationTable("ollama", "Ollama", client, current, {
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.keepColumns = true
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("ollama", "Ollama", client, table)
    const RemovalPrompt = removal.view
    const catalogs = new PackageSources(platform.os, true, client, ["brew"])
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "ollama", label: "Ollama", installed: list.refreshAfterChange,
    })
    const versions = {
      catalogs, operations,
      static: source,
      homepage: { label: "Ollama", url: "https://ollama.com/download" },
    }
    const files = createDocuments(client, list.current, list.saveWithRestart(client.saveConfig))

    const models = createModels(client, list, current)
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{t("ollama.empty")}</Text>
          </View>}
          /> },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "models", title: () => t("ollama.models"), page: models.Page },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "logs", title: () => t("ollama.log"), page: files.Logs },
    ]

    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    const controls = ownedServiceControls(list, scan)
    return {
      page: () => <ModulePage id="ollama-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      ...controls,
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      tick: () => { void list.refreshStatus() },
      inUse: () => controls.monitor() || models.busy() || files.busy() || source.busy() || source.active() || operations.pending() || sessions.owns("ollama"),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { models.dispose(); removal.close(); source.dispose(); operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
