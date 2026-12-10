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
