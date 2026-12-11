import { platform } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { confirm } from "../../components/UI"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"

registerMessages("caddy", { log: ["Log", "日志"] })

export function createCaddyModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "caddy", moduleType: "webServer", label: { en: "Caddy", zh: "Caddy" },
    icon: "caddy", asideIndex: 1, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient("caddy")
    const { list, provider } = serviceInstallationTable("caddy", "Caddy", client, current, {switchVersion: bin => client.control("start", bin)})
    const catalogs = new PackageSources(platform.os, false, client)
    const navigation = versionTabs(catalogs.options.length > 0)
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "caddy", label: "Caddy", installed: list.refreshAfterChange,
    })
    const versions = { catalogs, operations, homepage: {
      label: "Caddy", url: "https://github.com/caddyserver/caddy/releases",
    }}
    const document = new DocumentController({
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      fail,
      discard: () => confirm(t("reload"), t("discard")),
      saved: file => notify("saved", file.path),
    })
    const log = "error"
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} onVersions={() => navigation.choose("versions")} /> },
      { id: "versions", title: () => t("versions"), page: () => <VersionManager provider={versions} /> },
      { id: "config", title: () => t("config"), page: () =>
        <Configuration editorId="caddy-config-editor" language="conf" document={document} tools={client.configTools}
          check={{ disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") }} /> },
      { id: "logs", title: () => t("caddy.log"), page: () =>
        <LogView editorId="caddy-log" label="caddy.log" read={cursor => client.readLog(log, cursor)}
          reveal={() => client.revealLog(log)} clear={() => client.clearLog(log)} fail={fail} /> },
    ]
    const scan = async () => {
      const result = await list.scan(false)
      if (result && current()) navigation.scanned(list.selected())
      return result
    }
    return {
      page: () => <ModulePage id="caddy-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      monitor: list.serviceInUse,
      inUse: () => list.serviceInUse() || document.saving() || operations.pending() || sessions.owns("caddy"),
      dirty: document.dirty,
      tick: () => { void list.refreshStatus() },
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
