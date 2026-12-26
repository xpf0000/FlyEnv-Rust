import { signal } from "nsh"
import { request, type InstalledList, type ListTarget, type VersionPreferences } from "../../bridge"
import type { SiteServer } from "./SiteLogs"

const engines: SiteServer[] = ["nginx", "caddy", "apache", "frankenphp"]

// App.vue discovers visible services before the original Host menus use them.
// A lazy service's initialize() may choose and persist the first version. A
// Site consumer only needs the existing discovery query, with the same dirs.
async function discover(cold: SiteServer[], current: () => boolean) {
  const profiles = await Promise.all(cold.map(async module => {
    try {
      const {dirs} = await request<VersionPreferences>(module + "Preferences.get")
      return {module, dirs}
    } catch {
      // A missing profile must not replace a custom scan scope with [].
      return undefined
    }
  }))
  const targets: ListTarget[] = profiles.filter(profile => profile !== undefined)
  if (!targets.length || !current()) return []
  const rows = await request<InstalledList[]>("application.installed", {targets, mode:"load"})
  return cold.filter(engine => rows.some(row =>
    row.module === engine && row.state === "ready" && !row.error && row.items.length > 0))
}

export function siteEngines(observed: (engine: SiteServer) => boolean | undefined, load = discover) {
  const found = signal<SiteServer[]>([])
  let generation = 0
  let scope = ""
  let pending: Promise<void> | undefined

  const observe = (hasSites: boolean, force = false) => {
    const cold = hasSites ? engines.filter(engine => observed(engine) === undefined) : []
    const key = cold.join(",")
    if (key === scope && (!force || pending)) return
    scope = key
    const token = ++generation
    const current = () => token === generation
    found.set([])
    pending = undefined
    if (!cold.length) return
    pending = load(cold, current).then(items => {
      if (current()) found.set(items)
    }, () => {
      // A failed read leaves the other row operations and all six log tabs
      // available. Re-entry or an explicit refresh can retry discovery.
    }).finally(() => { if (current()) pending = undefined })
  }
  return {
    installed: (engine: SiteServer) => observed(engine) ?? found().includes(engine),
    observe,
    ready: async () => { while (pending) await pending },
  }
}
