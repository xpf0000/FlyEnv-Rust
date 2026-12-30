import type { Installation } from "../../bridge"
import type { InstalledController } from "./ModuleInstalledItem"
import { serviceTargets, type StartupTarget } from "./StartupTargets"

// For providers retaining ownership of the original process when a binary is replaced.
// A version action must still match the file. The owner can always retry Stop.
export function ownedServiceControls<T extends Installation>(list: InstalledController<T>, scan: () => Promise<boolean>,
  options?: {
    switchVersion: boolean
    selectOnStart?: boolean
    sidebarReasons?: boolean
    hideRunningWhileBusy?: boolean
    unrecognized?: { candidate: boolean; message(): string }
  }) {
  const targets = serviceTargets(list, scan, options)
  const stopping = () => list.service()?.state === "stopping"
  const transitional = () => stopping() || list.service()?.state === "starting"
  const replaced = () => list.running() && !!list.service()?.error
  const monitor = () => list.serviceInUse() || transitional()
  return {
    monitor,
    service: {
      fetching: list.serviceBusy,
      running: () => !(options?.hideRunningWhileBusy && list.changingService()) && (list.running() || stopping()),
      disabled: () => list.serviceBusy() || !list.service() || list.service()?.state === "starting" ||
        (!stopping() && !list.running() && !list.selected()),
      disabledReason: () => {
        if (options?.sidebarReasons) {
          if (list.serviceBusy() || transitional()) return "sidebarSwitch.busy"
          if (!list.selected()) return list.installations().some(v => v.version)
            ? "sidebarSwitch.selectVersion" : "sidebarSwitch.installVersion"
        }
        return list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable"
      },
      toggle: () => {
        if (stopping()) void list.serviceAction("stop", list.service()?.bin ?? "")
        else list.toggleService()
      },
    },
    groupControl: async (action: "start" | "stop", interactive = true) => {
      if (transitional() || replaced()) return false
      return list.groupControl(action, interactive)
    },
    startupTargets: async (): Promise<StartupTarget[]> => {
      const entries = (await targets()).map<StartupTarget>(target => {
        const invalid = () => replaced() && target.bin === list.service()?.bin
        return {
          ...target,
          state: () => invalid() ? "invalid" : target.state(),
          async run(action, interactive) {
            if (invalid()) throw new Error(list.service()?.error || "Installation changed")
            await target.run(action, interactive)
          },
        }
      })
      // An installed path with no version matches a saved member. Starting it
      // fails at the version guard and respects the group's continue-on-error
      // setting. Never hand off a running service to an unverified executable.
      const unrecognized = options?.unrecognized
      if (unrecognized) {
        const paths = new Set(entries.map(entry => entry.identity))
        for (const issue of list.issues()) {
          if (issue.error.code !== "version" || paths.has(issue.installDir)) continue
          paths.add(issue.installDir)
          entries.push({
            kind: "service-version", identity: issue.installDir, path: issue.installDir,
            bin: issue.bin, label: issue.bin, candidate: unrecognized.candidate,
            state: () => "stopped",
            async run() { throw new Error(unrecognized.message()) },
          })
        }
      }
      return entries
    },
  }
}
