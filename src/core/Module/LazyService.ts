import { signal } from "nsh"
import type { ModuleDefinition } from "../AppModules"

type Runtime = Required<Pick<ModuleDefinition, "page" | "service">> &
  Pick<ModuleDefinition, "refreshInstalled" | "monitor" | "tick" | "dirty" | "stopForExit" | "dispose" | "inUse"> & {
    initialize(): Promise<boolean>
  }
type Metadata = Omit<ModuleDefinition, keyof Runtime>

// Reading sidebar state must not construct the provider. A failed first access
// releases its flight so the next navigation or sidebar action can retry.
export function lazyService(metadata: Metadata, create: (current: () => boolean) => Runtime): ModuleDefinition {
  const runtime = signal<Runtime | null>(null)
  const ready = signal(false)
  const loading = signal(false)
  let disposed = false
  let pending: Promise<boolean> | undefined
  const current = () => !disposed
  const get = () => {
    let value = runtime()
    if (!value) {
      value = create(current)
      runtime.set(value)
    }
    return value
  }
  const initialize = (): Promise<boolean> => {
    if (disposed) return Promise.resolve(false)
    if (pending) return pending
    if (ready()) return Promise.resolve(true)
    loading.set(true)
    pending = Promise.resolve().then(() => current() && get().initialize()).then((ok) => {
      if (current()) ready.set(ok)
      return current() && ok
    }).finally(() => {
      pending = undefined
      if (current()) loading.set(false)
    })
    return pending
  }
  return {
    ...metadata,
    page: () => get().page(),
    initialize,
    service: {
      running: () => !!runtime()?.service.running(),
      disabled: () => loading() || (ready() && !!runtime()?.service.disabled()),
      toggle: () => {
        void initialize().then((ok) => {
          if (ok && !disposed && !get().service.disabled()) get().service.toggle()
        })
      },
    },
    monitor: () => !!runtime()?.monitor?.(),
    tick: () => runtime()?.tick?.(),
    refreshInstalled: () => runtime()?.refreshInstalled?.(),
    dirty: () => !!runtime()?.dirty?.(),
    inUse: () => !!runtime()?.inUse?.(),
    stopForExit: () => runtime()?.stopForExit?.() ?? Promise.resolve(true),
    dispose: () => {
      disposed = true
      runtime()?.dispose?.()
      runtime.set(null)
    },
  }
}
