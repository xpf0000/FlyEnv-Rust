import type { Installation } from "../../bridge"
import type { InstalledController } from "./ModuleInstalledItem"

export type MemberState = "running" | "executing" | "stopped" | "invalid"
export type MemberAction = "start" | "stop"

// The module that owns the installation or project supplies live state and controls.
export interface StartupTarget {
  kind: "service-version" | "language-project"
  identity: string
  path: string
  bin?: string
  legacyPath?: string
  label: string
  port?: number
  state(): MemberState
  run(action: MemberAction, interactive: boolean): Promise<void>
}

export function serviceTargets<Item extends Installation>(
  controller: InstalledController<Item>,
  load: () => Promise<boolean>,
  options?: {switchVersion: boolean},
): () => Promise<StartupTarget[]> {
  return async () => {
    if (!(await load()))
      throw new Error(controller.scanError() || "Installation list is unavailable")
    if (!(await controller.refreshStatus()) && !controller.serviceBusy())
      throw new Error("Service status is unavailable")
    return controller.installations().map((row) => {
      const state = (): MemberState => {
        const service = controller.service()
        if (
          controller.serviceBusy() ||
          (service?.bin === row.bin &&
            (service.state === "starting" || service.state === "stopping"))
        )
          return "executing"
        return service?.bin === row.bin && service.state === "running" ? "running" : "stopped"
      }
      return {
        kind: "service-version",
        identity: row.installDir,
        path: row.installDir,
        bin: row.bin,
        label: row.version,
        state,
        async run(action) {
          const previous = controller.service()
          // A cold group start preserves the preferred version. An explicit replacement
          // must follow the service table's successful switch before changing selection.
          const switching = action === "start" && !!previous?.pid && previous.bin !== row.bin
          if (switching && !options?.switchVersion) {
            throw new Error("Another version is already running")
          }
          if (!(await controller.serviceAction(action, row.bin, !switching))) {
            throw new Error(controller.service()?.error || "Service operation failed")
          }
          if (state() !== (action === "start" ? "running" : "stopped")) {
            throw new Error("Service did not reach the requested state")
          }
        },
      }
    })
  }
}
