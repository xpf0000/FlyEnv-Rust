import "./lang"
import type { ModuleDefinition } from "../../core/AppModules"
import { dirty } from "./Files"
import { notify } from "../../core/Notification"
import {
  loadProfile,
  refreshStatus,
  running,
  scan,
  selected,
  service,
  serviceAction,
  serviceBusy,
  toggleService,
} from "../../store"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { loadCatalog, createVersionProvider } from "./VersionProvider"
import type { PackageCommand } from "../../components/VersionManager/Provider"
import NginxPage from "./Index"
import { nginxPackageTerminal } from "./Terminal"

export function createNginxModule(sessions: TerminalSessions): ModuleDefinition {
  function openTerminal(action: PackageCommand) {
    if (action === "shell") {
      sessions.show(sessions.shell)
      return
    }
    const changesPackage = action === "install" || action === "uninstall"
    // The Versions page already obtained explicit confirmation for the initial operation.
    sessions.show(nginxPackageTerminal(action, changesPackage, code => {
      notify("packageChanged", undefined, code !== 0, { code })
      void loadCatalog()
      void scan()
    }))
  }
  const versions = createVersionProvider(openTerminal)
  return {
    typeFlag: "nginx",
    moduleType: "webServer",
    label: { en: "Nginx", zh: "Nginx" },
    icon: "nginx",
    asideIndex: 2,
    isService: true,
    isTray: true,
    capabilities: ["service", "versions", "config", "logs", "terminal"],
    page: () => <NginxPage versions={versions} />,
    service: {
      running,
      disabled: () => !selected() || serviceBusy() || !service(),
      toggle: toggleService,
    },
    initialize: () => {
      void refreshStatus()
      void loadProfile()
    },
    tick: () => {
      void refreshStatus()
    },
    refreshInstalled: () => {
      void scan()
    },
    dirty,
    stopForExit: async () => {
      if (serviceBusy()) {
        notify("busy")
        return false
      }
      return !running() || (await serviceAction("stop", service()?.bin ?? selected()))
    },
  }
}
