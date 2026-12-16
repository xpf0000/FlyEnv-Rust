import type { ModuleDefinition } from "../core/AppModules"

export function createExitHandler(
  modules: () => ModuleDefinition[],
  confirm: (dirty: boolean) => Promise<boolean>,
  finish: () => Promise<void>,
  report: (error: unknown) => void,
) {
  let pending: Promise<void> | undefined
  async function exit() {
    if (!(await confirm(modules().some((module) => module.dirty?.())))) return
    await finish()
  }
  return () => {
    if (!pending)
      pending = exit()
        .catch(report)
        .finally(() => {
          pending = undefined
        })
    return pending
  }
}

// The host waits 30s per request. A graceful tunnel shutdown may take 40s.
// Admission joins the ongoing cleanup without launching another stop.
export async function waitForShutdown(shutdown: () => Promise<unknown>) {
  try {
    await shutdown()
  } catch (error) {
    if ((error as { code?: string } | null)?.code !== "shutdown_unknown") throw error
    await shutdown()
  }
}
