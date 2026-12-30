import { signal } from "nsh"
import { BackendError } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { apacheVersions } from "./Versions"
import { legacySettings } from "./Directives"
import { Common } from "./Common"
import { confirm } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { messageError } from "../../core/Notification"
import { t } from "../../lang"

export function createApacheModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "apache", moduleType: "webServer", label: {en: "Apache", zh: "Apache"},
    icon: "apache", asideIndex: 1, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient("apache")
    const {list, provider} = serviceInstallationTable("apache", "Apache", client, current, {
      selectFirst: true, bindRowStop: true, onError: messageError,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive),
    })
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
        messageError(after.error, "apache.exited")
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
    const versions = apacheVersions(sessions, client, list.refreshAfterChange)
    const { navigation } = versions
    const docs: VersionDocuments = new VersionDocuments({
      refreshOnOpen: true, current: list.current,
      target: async bin => ({kind: "apache:" + bin, bin, logs: {error: "error", access: "access"}}),
      read: client.readConfig,
      missingMessage: error => error instanceof BackendError && error.code === "missing" ? t("apache.missing") : undefined,
      save: list.saveWithRestart(client.saveConfig),
      tools: kind => ({
        ...client.configToolsFor(kind),
        reloadDefault: client.configToolsFor(kind).defaults,
        importFile: async () => {
          const document = docs.document({kind})
          const before = document.draft(), session = document.editSession()
          const valid = () => current() && kind === "apache:" + list.selected() &&
            document.draft() === before && document.editSession() === session
          const source = await client.configTools.importFile()
          if (source === null || !valid()) return null
          const merged = legacySettings(source, before)
          if (merged === null) return source
          if (!merged) throw new Error(t("apache.ambiguous"))
          const accepted = await confirm(t("apache.importLegacy"), t("apache.merge") + "\n\n" + merged.summary)
          return accepted && valid() ? merged.text : null
        },
      }),
      log: client.readLog, clear: client.clearLog, clearConfirmed: client.clearConfirmedLog, reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: {disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")},
    }, {
      configId: "apache-config-editor", language: "conf", fileCard: true, monacoLogLayout: true,
      common: (document, setValid) => <Common document={document} setValid={setValid} />,
      logId: "apache-error-log", logName: "error", logLabel: () => t("errorLog"),
    })
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose} />},
      versions.tab,
      {id: "config", title: () => t("config"), page: docs.config},
      {id: "error", title: () => t("errorLog"), page: docs.log},
      {id: "access", title: () => t("accessLog"), page: () => docs.logPage("apache-access-log", () => t("accessLog"), "access")},
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="apache-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {fetching: list.serviceBusy, installed: () => !!list.installations().length, running: list.running, disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService},
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || docs.busy() || versions.inUse(), dirty: docs.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() }, dispose: () => { versions.dispose(); list.invalidate() },
    }
  })
}
