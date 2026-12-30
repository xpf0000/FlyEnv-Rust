import { signal } from "nsh"
import type { ModuleDefinition } from "../AppModules"

type Runtime = Required<Pick<ModuleDefinition, "page">> &
  Pick<ModuleDefinition, "service" | "startupTargets" | "groupControl" | "refreshInstalled" | "refreshVersionPreferences" | "monitor" | "tick" | "dirty" | "dispose" | "inUse" | "canLeave"> & {
    initialize(): Promise<boolean>
  }
type Metadata = Omit<ModuleDefinition, keyof Runtime> & { loadingReason?: string }

// Reading sidebar state must not construct the provider. A failed first access
// releases its flight so the next navigation or sidebar action can retry.
export function lazyModule({ loadingReason = "loading", ...metadata }: Metadata, create: (current: () => boolean) => Runtime): ModuleDefinition {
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
    groupControl: (metadata.isService && metadata.asideSwitch) || metadata.capabilities?.some(cap => cap === "service" || cap === "projectServices")
      ? async (action, interactive) => current() && !!await get().groupControl?.(action, interactive) : undefined,
    startupTargets: metadata.capabilities?.some(cap => cap === "service" || cap === "projectServices")
      ? async () => current() ? (get().startupTargets?.() ?? []) : [] : undefined,
    service: metadata.asideSwitch || metadata.capabilities?.some(cap => cap === "service" || cap === "projectServices") ? {
      // An unopened owner has no observation yet. Reading it must not load
      // the page, select a version, or conflate it with a known empty list.
      initialized: ready,
      fetching: () => loading() || !!runtime()?.service?.fetching?.(),
      installed: () => ready() ? runtime()?.service?.installed?.() : undefined,
      runningVersions: () => runtime()?.service?.runningVersions?.() ?? [],
      running: () => !!runtime()?.service?.running(),
      disabled: () => loading() || (ready() && !!runtime()?.service?.disabled()),
      disabledReason: () => loading() ? loadingReason : runtime()?.service?.disabledReason?.(),
      toggle: () => {
        // First access can reveal a process already in the requested state.
        const requested = !runtime()?.service?.running()
        void initialize().then((ok) => {
          const service = ok && !disposed ? get().service : undefined
          if (service && !service.disabled() && service.running() !== requested) service.toggle()
        })
      },
    } : undefined,
    monitor: () => !!runtime()?.monitor?.(),
    tick: () => runtime()?.tick?.(),
    refreshInstalled: () => runtime()?.refreshInstalled?.(),
    refreshVersionPreferences: () => {
      const owner = runtime()
      if (owner?.refreshVersionPreferences) owner.refreshVersionPreferences()
      else owner?.refreshInstalled?.()
    },
    dirty: () => !!runtime()?.dirty?.(),
    canLeave: () => runtime()?.canLeave?.() ?? Promise.resolve(true),
    inUse: () => !!runtime()?.inUse?.(),
    dispose: () => {
      disposed = true
      runtime()?.dispose?.()
      runtime.set(null)
    },
  }
}

export function lazyService(
  metadata: Metadata,
  create: (current: () => boolean) => Runtime & Required<Pick<ModuleDefinition, "service">>,
): ModuleDefinition {
  return lazyModule(metadata, create)
}
