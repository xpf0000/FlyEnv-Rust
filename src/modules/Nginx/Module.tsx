import { serviceTargets } from "../../core/Module/StartupTargets"
import "./lang"
import { lazyService } from "../../core/Module/LazyService"
import type { ModuleDefinition } from "../../core/AppModules"
import { dirty } from "./Files"
import { notify } from "../../core/Notification"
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
import { shellTerminal } from "../../components/Terminal/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { createVersionProvider } from "./VersionProvider"
import { HomebrewController } from "../../components/VersionManager/brew/Controller"
import { confirm } from "../../components/UI"
import { platform } from "nsh"
import { t } from "../../lang"
import NginxPage from "./Index"
import { nginxPackageTerminal } from "./Terminal"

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
  const packages = new HomebrewController({
    sessions,
    shell: {
      ...shellTerminal("shell", {
        module: "nginx",
        onExit: () => {
          if (current()) void refreshAfterChange()
        },
      }),
      title: () => "Nginx · " + t("terminal"),
    },
    request: (action) => nginxPackageTerminal(action, action !== "version"),
    confirm: (command) => confirm("Homebrew", t("confirmBrew", { command })),
    refresh: [
      {
        get name() {
          return t("installed")
        },
        run: refreshAfterChange,
      },
      {
        get name() {
          return t("versions")
        },
        run: () => versions.static.refresh(),
      },
      {
        name: "Homebrew",
        run: () => versions.catalogs.load("brew", true),
      },
    ],
    busy: () => notify("busy"),
    complete: (result) => {
      if (result.outcome === "openFailed") {
        notify("operationFailed", result.error, true)
        return
      }
      const detail = result.refreshErrors.length
        ? t("packageRefreshFailed", { sources: result.refreshErrors.join(", ") })
        : undefined
      notify(result.outcome === "canceled" ? "terminalCanceled" : "packageChanged", detail, result.outcome !== "succeeded", { code: result.code })
    },
  })
  const versions = createVersionProvider(
    sessions,
    platform.os === "windows"
      ? undefined
      : {
          formula: "nginx",
          run: (action) => {
            void packages.run(action)
          },
        },
  )
  return {
    groupControl: installed.groupControl,
    startupTargets: serviceTargets(installed, () => profileLoaded() ? scan(false) : loadProfile(current), { switchVersion: true }),
    page: () => <NginxPage versions={versions} />,
    service: {
      running,
      disabled: () => (!running() && !selected()) || serviceBusy() || !service(),
      disabledReason: () => serviceBusy() ? "busy" : !selected() ? "notSelected" : "serviceStatusUnavailable",
      toggle: toggleService,
    },
    initialize: async () => {
      packages.activate()
      return (await Promise.all([refreshStatus(), loadProfile(current)])).every(Boolean)
    },
    // A graceful stop can outlive the request timeout. Observe the old
    // master until it exits so the user can retry without reopening the page.
    monitor: () => serviceInUse() || service()?.state === "stopping",
    inUse: () => serviceInUse() || versions.static.active() || versions.static.busy() || packages.pending() || versions.operations.pending() || sessions.owns("nginx"),
    tick: () => {
      void refreshStatus()
    },
    refreshInstalled: () => {
      void refreshAfterChange()
    },
    refreshVersionPreferences: () => { void refreshVersionPreferences(current).catch(fail) },
    dispose: () => {
      invalidateInstalled()
      packages.dispose()
      versions.operations.dispose()
      versions.static.dispose()
      versions.catalogs.dispose()
    },
    dirty,

  }
}
