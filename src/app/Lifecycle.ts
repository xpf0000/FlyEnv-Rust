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
    for (const module of modules()) {
      if (module.stopForExit && !(await module.stopForExit())) return
    }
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
