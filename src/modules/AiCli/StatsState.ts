import { signal } from "nsh"
import { notify } from "../../core/Notification"
import type { ProviderItem, StatGroup } from "./OpenCode/Wire"

export type StatsApi = {
  current(): boolean
  stats(days: number): Promise<StatGroup[]>
  providers(): Promise<ProviderItem[]>
}

// The OpenCode module retains the chosen period across tab remounts. Only one
// subprocess can run at a time, and a new choice supersedes its pending result.
export function createStatsState(api: StatsApi) {
  const days = signal(0)
  let disposed = false
  const active = () => !disposed && api.current()
  function resource<T>(load: (key: number) => Promise<T[]>, key = () => 0) {
    const rows = signal<T[]>([])
    const loading = signal(false)
    async function refresh() {
      if (!active() || loading()) return
      loading.set(true)
      try {
        while (active()) {
          const requested = key()
          try {
            const value = await load(requested)
            if (active() && requested === key()) rows.set(value)
          } catch {
            if (active() && requested === key()) {
              rows.set([])
              notify("operationFailed", undefined, true)
            }
          }
          if (requested === key()) break
        }
      } finally {
        if (!disposed) loading.set(false)
      }
    }
    return { rows, loading, refresh }
  }
  const stats = resource(api.stats, days)
  const providers = resource(api.providers)
  return {
    days, stats, providers,
    select(value: number) {
      if (active() && days() !== value && [0, 7, 30].includes(value)) {
        days.set(value)
        void stats.refresh()
      }
    },
    inUse: () => !disposed && (stats.loading() || providers.loading()),
    dispose() {
      disposed = true
      stats.rows.set([])
      providers.rows.set([])
    },
  }
}
export type StatsState = ReturnType<typeof createStatsState>
