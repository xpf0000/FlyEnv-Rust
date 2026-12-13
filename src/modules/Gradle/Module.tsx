import { platform, signal } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { installationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import type { ExtraSource } from "../../components/VersionManager/Provider"
import { lazyModule } from "../../core/Module/LazyService"
import { registerMessages, t } from "../../lang"

registerMessages("gradle", {
  cleanup: ["Gradle was removed. Some files remain.", "已移除 Gradle，仍有部分文件需要清理。"],
})

export function createGradleModule(sessions: TerminalSessions,
  createSdkman: (current: () => boolean, installed: () => Promise<boolean>) => ExtraSource,
) {
  return lazyModule({
    typeFlag: "gradle",
    moduleType: "language",
    label: { en: "Gradle", zh: "Gradle" },
    icon: "gradle",
    asideIcon: { size: 23 },
    asideIndex: 19,
    isService: false,
    platforms: ["macOS"],
    capabilities: ["installations", "versions", "packageCatalog"],
  }, current => {
    const client = new ModuleClient("gradle")
    const table = installationTable("gradle", "Gradle", client, current)
    const { list, provider } = table
    provider.keepColumns = true
    const tab = signal("service")
    const archive = managedArchiveSource("gradle", "Gradle", client, table, {
      prefix: "gradle", executable: "bin/gradle",
    })
    const Removal = archive.removal.view
    const catalogs = new PackageSources(platform.os, true, client)
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "gradle", label: "Gradle", installed: list.refreshAfterChange, portPresenceOnly: true,
    })
    const sdkman = createSdkman(current, list.refreshAfterChange)
    const useSdkman = signal(false)
    const versions = {
      catalogs, operations, static: archive.source,
      extra: { ...sdkman, id: "sdkman", title: "SDKMAN", selected: useSdkman, select: useSdkman.set },
      homepage: { label: "Gradle", url: "https://gradle.org/releases/" },
    }
    const tabs = [
      { id: "service", title: () => t("service"),
        page: () => <ServiceManager provider={provider} onNavigate={tab.set} /> },
      { id: "versions", title: () => t("versions"),
        page: () => <><VersionManager provider={versions} /><Removal /></> },
    ]
    return {
      page: () => <ModulePage id="gradle-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      initialize: () => list.scan(false),
      refreshInstalled: () => { void list.refreshAfterChange() },
      inUse: () => operations.pending() || sessions.owns("gradle") || sdkman.pending() ||
        archive.source.active() || archive.source.busy(),
      dispose: () => {
        sdkman.dispose()
        operations.dispose()
        catalogs.dispose()
        archive.removal.close()
        archive.source.dispose()
        list.invalidate()
      },
    }
  })
}
