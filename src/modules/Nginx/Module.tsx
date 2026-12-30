import { serviceTargets } from "../../core/Module/StartupTargets"
import "./lang"
import { lazyService } from "../../core/Module/LazyService"
import type { ModuleDefinition } from "../../core/AppModules"
import { dirty } from "./Files"
import {
  serviceInUse,
  installed, profileLoaded, scan,
  loadProfile,
  invalidateInstalled,
  refreshStatus,
  running,
  refreshAfterChange,
  refreshVersionPreferences,
  fail,
  selected,
  service,
  serviceBusy,
  toggleService,
} from "./Store"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { createVersionProvider } from "./VersionProvider"
import NginxPage from "./Index"

export function createNginxModule(sessions: TerminalSessions): ModuleDefinition {
  return lazyService({
    typeFlag: "nginx",
    moduleType: "webServer",
    label: { en: "Nginx", zh: "Nginx" },
    icon: "nginx",
    asideIndex: 2,
    isService: true,
    isTray: true,
    capabilities: ["installations", "packageCatalog", "check", "service", "versions", "config", "logs", "terminal"],
  }, (current) => createRuntime(sessions, current))
}

function createRuntime(sessions: TerminalSessions, current: () => boolean) {
  const versions = createVersionProvider(sessions)
  return {
    groupControl: installed.groupControl,
    startupTargets: serviceTargets(installed, () => profileLoaded() ? scan(false) : loadProfile(current), { switchVersion: true }),
    page: () => <NginxPage versions={versions} />,
    service: {
      fetching: installed.serviceBusy,
      installed: () => !!installed.installations().length,
      running,
      disabled: () => (!running() && !selected()) || serviceBusy() || !service(),
      disabledReason: () => serviceBusy() ? "busy" : !selected() ? "notSelected" : "serviceStatusUnavailable",
      toggle: toggleService,
    },
    initialize: async () => {
      return (await Promise.all([refreshStatus(), loadProfile(current)])).every(Boolean)
    },
    // A graceful stop can outlive the request timeout. Observe the old
    // master until it exits so the user can retry without reopening the page.
    monitor: () => serviceInUse() || service()?.state === "stopping",
    inUse: () => serviceInUse() || versions.static.active() || versions.static.busy() || versions.operations.pending() || sessions.owns("nginx"),
    tick: () => {
      void refreshStatus()
    },
    refreshInstalled: () => {
      void refreshAfterChange()
    },
    refreshVersionPreferences: () => { void refreshVersionPreferences(current).catch(fail) },
    dispose: () => {
      invalidateInstalled()
      versions.operations.dispose()
      versions.static.dispose()
      versions.catalogs.dispose()
    },
    dirty,

  }
}
