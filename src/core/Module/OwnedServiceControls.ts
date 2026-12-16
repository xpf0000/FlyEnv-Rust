import type { Installation } from "../../bridge"
import type { InstalledController } from "./ModuleInstalledItem"
import { serviceTargets, type StartupTarget } from "./StartupTargets"

// For providers retaining ownership of the original process when a binary is replaced.
// A version action must still match the file. The owner can always retry Stop.
export function ownedServiceControls<T extends Installation>(list: InstalledController<T>, scan: () => Promise<boolean>) {
  const targets = serviceTargets(list, scan)
  const stopping = () => list.service()?.state === "stopping"
  const transitional = () => stopping() || list.service()?.state === "starting"
  const replaced = () => list.running() && !!list.service()?.error
  const monitor = () => list.serviceInUse() || transitional()
  return {
    monitor,
    service: {
      running: () => list.running() || stopping(),
      disabled: () => list.serviceBusy() || !list.service() || list.service()?.state === "starting" ||
        (!stopping() && !list.running() && !list.selected()),
      disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
      toggle: () => {
        if (stopping()) void list.serviceAction("stop", list.service()?.bin ?? "")
        else list.toggleService()
      },
    },
    groupControl: async (action: "start" | "stop") => {
      if (transitional() || replaced()) return false
      return list.groupControl(action)
    },
    startupTargets: async (): Promise<StartupTarget[]> => (await targets()).map(target => {
      const invalid = () => replaced() && target.bin === list.service()?.bin
      return {
        ...target,
        state: () => invalid() ? "invalid" : target.state(),
        async run(action, interactive) {
          if (invalid()) throw new Error(list.service()?.error || "Installation changed")
          await target.run(action, interactive)
        },
      }
    }),
  }
}
