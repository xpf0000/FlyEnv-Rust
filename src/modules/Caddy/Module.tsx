import { platform, signal } from "nsh"
import type { ModuleDefinition } from "../../core/AppModules"
import type { Installation } from "../../bridge"
import type { Operations } from "./Wire"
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
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, messageError, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"

registerMessages("caddy", {
  log: ["Log", "日志"],
  exited: ["Caddy stopped unexpectedly", "Caddy 意外退出"],
  cleanup: ["Caddy was removed. Some files remain.", "已移除 Caddy，仍有部分文件需要清理。"],
  logChanged: ["Reload the Caddy log before clearing it.", "请重新加载 Caddy 日志后再清空。"],
})

// A successful first Site save is independent of this follow-up. Use the
// ordinary service action so failed checks leave the saved site available.
export async function startFirstCaddySite(owner: ModuleDefinition, revision: string) {
  if (platform.os !== "macos" || owner.monitor?.()) return
  try {
    if (!await owner.initialize?.() || owner.service?.disabled() || owner.monitor?.()) return
    const client = new ModuleClient<Installation, Operations>("caddy")
    if (await client.specific("firstSiteReady", { revision }) && !owner.monitor?.()) {
      await owner.groupControl?.("start", false)
    }
  } catch (error) {
    messageError(error)
  }
}

export function createCaddyModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "caddy", moduleType: "webServer", label: { en: "Caddy", zh: "Caddy" },
    icon: "caddy", asideIndex: 3, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "packageCatalog", "versions", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("caddy")
    const table = serviceInstallationTable("caddy", "Caddy", client, current, {
      selectFirst: true, bindRowStop: true, retryRestart: true, onError: messageError,
      switchVersion: bin => client.control("start", bin),
    })
    const { list, provider } = table
    provider.keepColumns = true
    // A failed command is already reported by the table. Several monitors can
    // await the same poll, so report an unexpected exit once per running PID.
    const exited = signal<number | null>(null)
    const refresh = list.refreshStatus
    list.refreshStatus = async () => {
      const before = list.service()
      if (!await refresh() || !current()) return false
      const after = list.service()
      if (before?.state === "running" && after?.state === "error" && after.error &&
          before.generation === after.generation && exited() !== after.generation && !list.serviceBusy()) {
        exited.set(after.generation)
        messageError(after.error, "caddy.exited")
      }
      return true
    }
    if (provider.service) {
      const status = provider.service.status
      provider.service.status = () => {
        const row = status()
        return row?.state === "error" && list.service()?.generation === exited() ? { ...row, error: null } : row
      }
    }
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("caddy", "Caddy", client, table, { current, onError: messageError })
    const Removal = removal.view
    const catalogs = new PackageSources(platform.os, platform.os === "macos", client)
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "caddy", label: "Caddy", inlineBrew: true, installed: list.refreshAfterChange,
    })
    const versions = {
      catalogs, operations, static: platform.os === "macos" ? source : undefined,
      homepage: { label: "Caddy", url: "https://github.com/caddyserver/caddy/releases" },
    }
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
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose} /> },
      { id: "versions", title: () => t("versions"), page: () => <><VersionManager provider={versions} /><Removal /></> },
      { id: "config", title: () => t("config"), page: () =>
        <Configuration editorId="caddy-config-editor" language="conf" document={document} tools={{ ...client.configTools, reloadDefault: client.configTools.defaults }}
          check={{ disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") }} /> },
      { id: "logs", title: () => t("caddy.log"), page: () =>
        <LogView editorId="caddy-log" label="caddy.log" read={cursor => client.readLog(log, cursor)}
          reveal={() => client.revealLog(log)} clear={cursor => {
            if (!cursor) throw new Error(t("caddy.logChanged"))
            return client.clearLog(log, cursor.id)
          }} fail={fail} /> },
    ]
    let polling = false
    let lastFailure = ""
    const tick = async () => {
      if (polling) return
      polling = true
      try {
        if (!await list.refreshStatus() || !current() || !list.running() ||
            list.serviceBusy() || document.saving()) return
        if (await client.specific("reloadChanged", {}) && current()) await list.refreshStatus()
        lastFailure = ""
      } catch (error) {
        if (current() && lastFailure !== String(error)) messageError(error)
        lastFailure = String(error)
      } finally {
        polling = false
      }
    }
    const scan = async () => {
      const result = await list.scan(false)
      if (result && current()) navigation.scanned(list.selected())
      return result
    }
    return {
      page: () => <ModulePage id="caddy-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        installed: () => !!list.installations().length,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      monitor: list.serviceInUse,
      inUse: () => list.serviceInUse() || document.saving() || operations.pending() || sessions.owns("caddy") || source.busy() || source.active(),
      dirty: document.dirty,
      tick: () => { void tick() },
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { operations.dispose(); catalogs.dispose(); removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
