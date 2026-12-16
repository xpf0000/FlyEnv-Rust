import { signal } from "nsh"
import { request, type MarketItem, type PluginCatalog } from "../../../bridge"
import { hasActiveLicense } from "../../../store/License"
import { locale } from "../../../lang"
import { tr } from "./lang"

export function pluginDescription(item: MarketItem) {
  return (locale() === "zh-CN" ? item.descriptionZh : item.descriptionEn) ||
    item.descriptionEn || item.descriptionZh || ""
}

// Match Setup/Plugins/controller.ts at c39c72d, including prerelease ordering.
export function comparePluginVersions(left: string, right: string) {
  const parse = (value: string) => {
    const match = value.match(/^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/)
    if (!match) return [0, 0, 0, ""] as const
    return [Number(match[1]), Number(match[2]), Number(match[3]), match[4] ?? ""] as const
  }
  const a = parse(left)
  const b = parse(right)
  for (let index = 0; index < 3; index++) {
    if (a[index] !== b[index]) return a[index] > b[index] ? 1 : -1
  }
  if (!a[3] && b[3]) return 1
  if (a[3] && !b[3]) return -1
  return a[3].localeCompare(b[3])
}

export function actionFor(item: MarketItem) {
  if (!item.compatible) return "UpdateFlyEnv"
  if (!item.installed) return "Install"
  return comparePluginVersions(item.version, item.installed) > 0 ? "Update" : "Reinstall"
}

function bounded<T>(operation: Promise<T>, mutation = false) {
  // Native requests deliver only final replies. Expiry cannot roll back a host operation.
  return new Promise<T>((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(tr("Timeout"))), mutation ? 600_000 : 120_000)
    operation.then(resolve, reject).finally(() => clearTimeout(timer))
  })
}

export function createPluginMarket() {
  const loading = signal(false)
  const busyById = signal(new Set<string>())
  const sourceBusy = signal(false)
  const catalog = signal<MarketItem[]>([])
  const installed = signal<MarketItem[]>([])
  const report = signal<PluginCatalog>({ items: [], diagnostics: [] })
  const sources = signal<string[]>([])
  const error = signal("")
  const licensed = signal(false)
  const restartRequired = signal(false)
  const acknowledgedSources = new Set<string>()
  const inFlight = new Map<string, Promise<void>>()
  let refreshSeq = 0
  let onLocal: ((snapshot: PluginCatalog) => void) | undefined
  function publish(snapshot: PluginCatalog) {
    report.set(snapshot)
    onLocal?.(snapshot)
  }
  type BeginChange = (id: string) => false | undefined | ((committed: boolean) => void)
  let beginChange: BeginChange | undefined
  function observeLocal(listener: (snapshot: PluginCatalog) => void, begin?: BeginChange) {
    beginChange = begin
    onLocal = listener
    // Startup reads only local state. A later market refresh owns the next snapshot.
    const seq = refreshSeq
    void bounded(request<PluginCatalog>("plugins.catalog")).then(snapshot => {
      if (seq === refreshSeq && listener === onLocal) publish(snapshot)
    }).catch(() => {})
  }

  function shared(key: string, operation: () => Promise<void>, fresh = false) {
    const existing = inFlight.get(key)
    if (!fresh && existing) return existing
    const task = operation().finally(() => {
      if (inFlight.get(key) === task) inFlight.delete(key)
    })
    inFlight.set(key, task)
    return task
  }

  function refresh(fresh = false) {
    return shared("refresh", async () => {
      const seq = ++refreshSeq
      loading.set(true)
      error.set("")
      const errors: string[] = []
      // A registry failure must not hide local installations or diagnostics.
      async function read<T>(operation: Promise<T>, apply: (value: T) => void) {
        try {
          const value = await bounded(operation)
          if (seq === refreshSeq) apply(value)
        } catch (e) {
          if (seq === refreshSeq) errors.push(e instanceof Error ? e.message : String(e))
        }
      }
      try {
        await Promise.all([
          read(request<MarketItem[]>("plugins.market"), value => catalog.set(value)),
          read(request<MarketItem[]>("plugins.installed"), value => installed.set(value)),
          read(request<string[]>("plugins.sources"), value => sources.set(value)),
          read(request<PluginCatalog>("plugins.catalog"), publish),
          read(hasActiveLicense(), value => licensed.set(value)),
        ])
      } finally {
        if (seq === refreshSeq) {
          error.set([...new Set(errors)].join("\n"))
          loading.set(false)
        }
      }
    }, fresh)
  }

  function source(url: string, add: boolean) {
    const key = url.trim()
    if (!key) return Promise.resolve()
    return shared("source", async () => {
      sourceBusy.set(true)
      try {
        const result = await bounded(request<string[]>(add ? "plugins.addSource" : "plugins.removeSource", {url: key}))
        sources.set(result)
        await refresh(true)
      } finally {
        sourceBusy.set(false)
      }
    })
  }

  function mutate(id: string, operation: () => Promise<boolean>, replacesOwner = true) {
    return shared("plugin:" + id, async () => {
      if (busyById().has(id)) throw new Error(tr("Changed"))
      const finish = replacesOwner ? beginChange?.(id) : undefined
      if (finish === false) throw new Error(tr("SaveDraft"))
      busyById.set(new Set(busyById()).add(id))
      // Expiring the observer cannot undo a host commit. Keep ownership until
      // the native reply and still apply a late successful replacement.
      async function commit() {
        let committed = false
        try {
          const synced = await operation()
          committed = true
          // A false reply means the install committed but renderer sync failed.
          restartRequired.set(!synced)
        } finally {
          if (finish) finish(committed)
        }
        await refresh(true)
      }
      return bounded(commit().finally(() => {
        const pending = new Set(busyById())
        pending.delete(id)
        busyById.set(pending)
      }), true)
    })
  }

  function install(item: MarketItem, acknowledged: boolean) {
    if (!item.compatible) throw new Error(tr("UpdateFlyEnv"))
    if (!licensed()) throw new Error(tr("LicenseRequiredTips"))
    if (!item.official && !acknowledged && !acknowledgedSources.has(item.source))
      throw new Error(tr("ThirdPartyInstallConfirm"))
    if (!item.official && item.source) acknowledgedSources.add(item.source)
    return mutate(item.id, () => request<boolean>("plugins.install", {
      artifactUrl: item.artifactUrl, sha256: item.sha256, apiVersion: item.apiVersion,
      id: item.id, version: item.version, source: item.official ? "official" : item.source,
    }))
  }
  function toggle(item: MarketItem) {
    return mutate(item.id, () => request<boolean>("plugins.toggle", {id: item.id, enabled: !item.enabled}), item.enabled)
  }
  function uninstall(item: MarketItem) {
    return mutate(item.id, () => request<boolean>("plugins.uninstall", {id: item.id}))
  }

  return { observeLocal, catalog, installed, report, sources, loading, busyById, sourceBusy, error,
    licensed, restartRequired, acknowledgedSources, refresh, source, install, toggle, uninstall }
}

// Per-process state keeps acknowledgements and pending operations across tab changes.
export const market = createPluginMarket()
