import { platform, signal, Text, View, untracked } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { installationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { lazyModule } from "../../core/Module/LazyService"
import { registerMessages, t } from "../../lang"

registerMessages("cloudflared", {
  empty: ["No Data", "暂无数据"],
  cleanup: ["Cloudflared was removed. Some files remain.", "已移除 Cloudflared，仍有部分文件需要清理。"],
})

export function createCloudflaredModule(sessions: TerminalSessions) {
  return lazyModule({
    typeFlag: "cloudflared", moduleType: "networkTunnel", label: { en: "Cloudflared", zh: "Cloudflared" },
    icon: "cloudflare", asideIcon: { size: 25, contain: true }, asideIndex: 20,
    isService: false, isTray: false, platforms: ["macOS"],
    capabilities: ["installations", "versions", "packageCatalog"],
  }, current => {
    const client = new ModuleClient<Installation>("cloudflared")
    const table = installationTable("cloudflared", "Cloudflared", client, current)
    const { list, provider } = table
    provider.keepColumns = true
    provider.versionLabelOnly = true
    const archive = managedArchiveSource("cloudflared", "cloudflared", client, table)
    const Removal = archive.removal.view
    const catalogs = new PackageSources(platform.os, true, client, ["brew"])
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "cloudflared", label: "Cloudflared", installed: list.refreshAfterChange,
    })
    const versions = {
      catalogs, operations, static: archive.source,
      homepage: { label: "Cloudflared", url: "https://github.com/cloudflare/cloudflared/releases" },
    }
    const tab = signal("service")
    const tabs = [
      { id: "service", title: () => t("service"),
        page: () => {
          untracked(() => { void list.scan(false) })
          return <ServiceManager provider={provider} emptyState={() =>
            <View class="h-[60px] items-center justify-center">
              <Text class="text-sm text-muted-foreground">{t("cloudflared.empty")}</Text>
            </View>} />
        } },
      { id: "versions", title: () => t("versions"),
        page: () => <><VersionManager provider={versions} /><Removal /></> },
    ]
    return {
      page: () => <ModulePage id="cloudflared-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      initialize: () => list.scan(false),
      refreshInstalled: () => { void list.refreshAfterChange() },
      inUse: () => operations.pending() || sessions.owns("cloudflared") ||
        archive.source.active() || archive.source.busy(),
      dispose: () => {
        operations.dispose()
        catalogs.dispose()
        archive.removal.close()
        archive.source.dispose()
        list.invalidate()
      },
    }
  })
}
