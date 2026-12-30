import { signal, untracked } from "nsh"
import { request, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { lazyModule } from "../../core/Module/LazyService"
import type { VersionPreferences } from "../../core/Module/VersionPreferences"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { TunnelList } from "./List"
import type { Action, Operations, State, Tunnel } from "./Wire"

export function createTunnelModule() {
  return lazyModule({
    typeFlag: "cloudflare-tunnel", moduleType: "networkTunnel",
    label: { en: "Cloudflare Tunnel", zh: "Cloudflare Tunnel" },
    icon: "cloudflare", asideIcon: { size: 24, contain: true }, asideIndex: 21, asideSwitch: true,
    isService: true, isTray: true, platforms: ["macOS"], capabilities: ["logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("cloudflare-tunnel")
    const state = signal<State>({ items: [], licensed: false })
    const pending = signal<string[]>([])
    const flights = new Map<string, { action: Action; result: Promise<boolean> }>()
    const items = () => state().items
    const running = () => items().some(item => !!item.pid)
    const busy = () => pending().length > 0 || items().some(item => item.busy)
    let generation = 0
    let refreshing = false
    let scan: Promise<Installation[]> | undefined
    function clients() {
      if (!scan) scan = request<VersionPreferences>("cloudflaredPreferences.get")
        .then(p => new ModuleClient<Installation>("cloudflared").scan(p.dirs, false))
        .finally(() => { scan = undefined })
      return scan
    }
    async function refresh() {
      const turn = ++generation
      refreshing = true
      try {
        const next = await client.specific("state", {})
        if (current() && turn === generation) {
          for (const item of next.items) if (item.busy)
            item.pid = items().find(old => old.id === item.id)?.pid ?? null
          state.set(next)
        }
        return current()
      } catch (error) {
        if (current() && turn === generation) fail(error)
        return false
      } finally {
        if (turn === generation) refreshing = false
      }
    }
    function control(item: Tunnel, action: Action): Promise<boolean> {
      const existing = flights.get(item.id)
      if (existing) return existing.action === action ? existing.result : Promise.resolve(false)
      if (item.busy || !current()) return Promise.resolve(false)
      const result = Promise.resolve().then(async () => {
        if (action !== "stop") await clients()
        if (!current()) return false
        return client.specific("control", { id: item.id, action })
      }).catch(error => { if (current()) fail(error); return false }).finally(async () => {
        if (current()) await refresh()
        flights.delete(item.id)
        pending.set([...flights.keys()])
      })
      flights.set(item.id, {action, result})
      pending.set([...flights.keys()])
      return result
    }
    async function groupControl(action: "start" | "stop") {
      if (!await refresh()) return false
      const targets = items().filter(item => !!item.pid !== (action === "start"))
      return (await Promise.all(targets.map(item => control(item, action)))).every(Boolean)
    }
    const tabs = [{ id: "service", title: () => t("service"), page: () => {
      untracked(() => { void refresh() })
      return <TunnelList client={client} state={state()} pending={pending()} control={control} refresh={refresh} />
    }}]
    return {
      page: () => <ModulePage id="tunnel-tabs" tabs={tabs} selected="service" onChange={() => {}} />,
      initialize: refresh, groupControl,
      service: {
        fetching: busy, running, disabled: () => !items().length || busy(),
        disabledReason: () => busy() ? "busy" : !items().length ? "tunnel.add" : undefined,
        toggle: () => { void groupControl(running() ? "stop" : "start").then(ok => { if (current() && ok) notify("success") }) },
      },
      monitor: () => running() || busy(),
      tick: () => { if (!refreshing && (running() || busy())) void refresh() },
      inUse: () => running() || busy(),
    }
  })
}
