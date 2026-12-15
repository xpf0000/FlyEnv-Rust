import { platform, signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { installationTable } from "../../components/ServiceManager/Installations"
import { nativeTerminalChannel } from "../../components/Terminal/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { lazyModule } from "../../core/Module/LazyService"
import { registerMessages, t } from "../../lang"
import { Certs } from "./Certs"
import { MkCertTask } from "./Task"
import type { Operations } from "./Wire"

registerMessages("mkcert", {
  cleanup: ["mkcert was removed. Some files remain.", "已移除 mkcert，仍有部分文件需要清理。"],
  certificates: ["Certificates", "证书"],
  select: ["Select", "请选择"],
  carootLabel: ["CA Root Path", "CA 根目录"],
  installCA: ["Install CA", "安装 CA"],
  generateAll: ["Generate all", "全部生成"],
  generate: ["Generate", "生成"],
  noSSLHosts: ["No hosts with SSL enabled. Enable SSL on a host first.", "没有启用 SSL 的主机，请先为主机启用 SSL。"],
  batchOk: ["Generated", "已生成"],
  batchFail: ["Failed", "失败"],
  batchSummary: ["{ok} succeeded, {fail} failed", "成功 {ok}，失败 {fail}"],
  confirm: ["OK", "确定"],
})

export function createMkCertModule(sessions: TerminalSessions) {
  return lazyModule({
    typeFlag: "mkcert", moduleType: "site", label: { en: "MkCert", zh: "MkCert" },
    icon: "sslmake", asideIcon: { size: 19 }, asideIndex: 23,
    isService: false, isTray: false, platforms: ["macOS"],
    capabilities: ["installations", "versions", "packageCatalog", "terminal"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("mkcert")
    const table = installationTable("mkcert", "mkcert", client, current)
    const { list, provider } = table
    provider.keepColumns = true
    const archive = managedArchiveSource("mkcert", "mkcert", client, table)
    const Removal = archive.removal.view
    const catalogs = new PackageSources(platform.os, true, client, ["brew"])
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "mkcert", label: "mkcert", installed: list.refreshAfterChange,
    })
    const versions = {
      catalogs, operations, static: archive.source,
      homepage: { label: "mkcert", url: "https://github.com/FiloSottile/mkcert/releases" },
    }
    const task = new MkCertTask(client, current, nativeTerminalChannel)
    const tab = signal("service")
    const tabs = [
      { id: "service", title: () => t("service"),
        page: () => <ServiceManager provider={provider} onNavigate={tab.set} /> },
      { id: "versions", title: () => t("versions"),
        page: () => <><VersionManager provider={versions} /><Removal /></> },
      { id: "certs", title: () => t("mkcert.certificates"),
        page: () => <Certs task={task} versions={list.installations()} /> },
    ]
    return {
      page: () => <ModulePage id="mkcert-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      initialize: async () => {
        const ok = await list.scan(false)
        if (ok && current() && !list.current()?.version && tab() === "service") tab.set("versions")
        return ok
      },
      refreshInstalled: () => { void list.refreshAfterChange() },
      inUse: () => task.active() || operations.pending() || sessions.owns("mkcert") ||
        archive.source.active() || archive.source.busy(),
      dispose: () => {
        task.dispose()
        operations.dispose()
        catalogs.dispose()
        archive.removal.close()
        archive.source.dispose()
        list.invalidate()
      },
    }
  })
}
