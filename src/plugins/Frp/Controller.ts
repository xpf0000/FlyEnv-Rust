// FlyEnv c39c72d plugins/frp{c,s}/render/controller.ts and frp-shared/renderer.ts.
import { signal } from "nsh"
import type { Installation, Service } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { locale } from "../../lang"
import type { ConfigRow, Operations, ProxyInput, ProxyRow } from "./frpc/Wire"
import { tr, type Key } from "./lang"

interface Runtime {
  service(): Service | null
  serviceBusy(): boolean
  refreshStatus(): Promise<boolean>
}

class Timeout extends Error {}
async function timed<T>(task: Promise<T>, privateCall = false) {
  let timer: ReturnType<typeof setTimeout> | undefined
  try {
    return await Promise.race([task, new Promise<never>((_, reject) => {
      timer = setTimeout(() => reject(new Timeout(tr("timeoutRefresh"))), privateCall ? 300000 : 30000)
    })])
  } finally {
    clearTimeout(timer)
  }
}

export function createDashboard(get: () => Promise<string>, open: (url: string) => Promise<{ opened: boolean }>,
  instance: () => string) {
  const opening = signal(false)
  async function show(visible: () => boolean = () => true) {
    const target = instance()
    if (!target || opening() || !visible()) return
    opening.set(true)
    try {
      const url = await timed(get())
      if (!visible() || instance() !== target) return
      if (!url) return notify("frp.disabled")
      if (!(await timed(open(url), true)).opened) throw new Error(tr("operationFailed"))
    } catch (error) {
      if (visible() && instance() === target) fail(error)
    } finally {
      opening.set(false)
    }
  }
  return { opening, show }
}

type List = "configs" | "proxies"
type Picker = (path: string, kind: "crt" | "key") => Promise<string | null>

export function createProfiles(client: ModuleClient<Installation, Operations>, current: () => boolean,
  runtime: Runtime, choose: Picker) {
  const configs = signal<ConfigRow[]>([])
  const proxies = signal<ProxyRow[]>([])
  const profile = signal("")
  const configError = signal("")
  const working = signal(false)
  const picking = signal(false)
  const loading = { configs: signal(false), proxies: signal(false) }
  const flights: Partial<Record<List, Promise<void>>> = {}
  const zh = () => locale() === "zh-CN"
  let pending: Promise<boolean> | undefined

  function read(list: List) {
    const previous = flights[list]
    if (previous) return previous
    loading[list].set(true)
    if (list === "configs") configError.set("")
    return flights[list] = Promise.resolve().then(async () => {
      if (!current()) return
      if (list === "configs") {
        const rows = await timed(client.specific("listConfigs", { zh: zh() }))
        if (current()) configs.set(rows)
      } else {
        const result = await timed(client.specific("getProxies", { zh: zh() }))
        if (!current()) return
        proxies.set(result.rows)
        profile.set(result.profile)
      }
    }).catch(error => {
      if (!current()) return
      if (list === "configs") configError.set(error instanceof Error ? error.message : String(error))
      else {
        proxies.set([])
        profile.set("")
      }
      fail(error)
    }).finally(() => {
      delete flights[list]
      loading[list].set(false)
    })
  }

  // Explicit lifecycle actions take precedence even when our last status poll
  // still shows the old owner. Never issue a general restart for a file edit.
  async function apply(before: Service | null, busy: boolean) {
    const state = runtime.service()
    if (busy || runtime.serviceBusy() || state?.state === "starting" || state?.state === "stopping")
      return notify("frp.pendingRestart")
    if (before?.state !== "running" || state?.state !== "running" || !before.bin || !before.generation ||
        before.bin !== state.bin || before.generation !== state.generation) return
    let failure = ""
    try {
      const result = await client.restartSaved(before.bin, before.generation)
      if (result.state !== "running" || result.bin !== before.bin || !result.generation)
        failure = result.error || tr("restartFailed")
    } catch (error) {
      const code = (error as { code?: string } | null)?.code
      if (code !== "superseded" && code !== "closed" && code !== "closing")
        failure = error instanceof Error ? error.message : String(error)
    } finally {
      if (current()) await runtime.refreshStatus().catch(error => { if (current()) fail(error) })
    }
    if (failure && current()) notify("frp.applyFailed", undefined, true, { error: failure })
  }

  function change(list: List, operation: () => Promise<boolean>, message?: Key, restart = true, report: (error: unknown) => void = fail) {
    if (!current() || working()) return Promise.resolve(false)
    const owner = runtime.service()
    const before = owner && { ...owner }
    const busy = runtime.serviceBusy() || owner?.state === "starting" || owner?.state === "stopping"
    working.set(true)
    return pending = Promise.all(Object.values(flights)).then(async () => {
      if (!current()) return false
      try {
        const changed = await timed(operation())
        if (!current()) return false
        if (message) notify("frp." + message)
        if (restart && changed) await apply(before, busy)
        return true
      } catch (error) {
        if (current()) (error instanceof Timeout ? fail : report)(error)
        // The serialized read below follows even a timed out write. Close its
        // drawer so an ambiguous result cannot be submitted a second time.
        return error instanceof Timeout
      }
    }).finally(async () => {
      if (current()) await read(list)
      pending = undefined
      working.set(false)
    })
  }

  // A newly attached view waits for the writer's final refresh. It may target
  // the other list (e.g. activation followed by navigating to Proxies).
  const load = (list: List) => pending ? pending.then(() => read(list)) : read(list)
  async function target(name: string) {
    await load("configs")
    if (configError()) throw new Error(configError())
    const row = configs().find(item => name ? item.name === name : item.active)
    if (!row) throw new Error(tr("fileMissing"))
    return row.name
  }

  async function pick(kind: "crt" | "key", path: string, report: (error: unknown) => void = fail) {
    if (!current() || picking()) return
    picking.set(true)
    try {
      const selected = await timed(choose(path, kind), true)
      if (current()) return selected
    } catch (error) {
      if (current()) report(error)
    } finally {
      picking.set(false)
    }
  }

  return {
    configs, proxies, profile, working, picking, loading, load, target, pick,
    busy: () => working() || picking() || loading.configs() || loading.proxies(),
    create: (name: string, note: string, report?: (error: unknown) => void) =>
      change("configs", () => client.specific("createConfig", { zh: zh(), name, note }), "profileCreated", false, report),
    note: (name: string, note: string) =>
      change("configs", () => client.specific("setConfigNote", { zh: zh(), name, note }), undefined, false),
    activate: (name: string) =>
      change("configs", () => client.specific("setActiveConfig", { zh: zh(), name }), "startupChanged"),
    async removeConfig(name: string) {
      let committed = false
      const ok = await change("configs", async () => {
        const restart = await client.specific("deleteConfig", { zh: zh(), name })
        committed = true
        return restart
      }, "profileDeleted")
      // A timed out call is ambiguous. Only a successful readback showing
      // absence permits us to release its draft without a receipt.
      return ok && (committed || (!configError() && !configs().some(row => row.name === name)))
    },
    saveProxy: (profile: string, name: string, proxy: ProxyInput, report?: (error: unknown) => void) =>
      change("proxies", () => name ? client.specific("updateProxy", { zh: zh(), profile, name, proxy })
        : client.specific("addProxy", { zh: zh(), profile, proxy }), "proxySaved", true, report),
    removeProxy: (profile: string, name: string) =>
      change("proxies", () => client.specific("removeProxy", { zh: zh(), profile, name }), "proxyDeleted"),
  }
}

export type Profiles = ReturnType<typeof createProfiles>

// A profile can own an unsaved host-editor draft across tab changes. Bind the
// confirmation to that exact draft and keep it until deletion is confirmed.
export function profileRemoval(
  documentFor: (name: string) => DocumentController | undefined,
  forget: (name: string) => void,
  confirm: (title: string, description: string) => Promise<boolean>,
) {
  const busy = (name: string) => !!documentFor(name)?.saving()
  async function remove(model: Profiles, name: string, visible: () => boolean) {
    if (busy(name) || model.working() || model.configs().length <= 1) return
    const document = documentFor(name)
    const draft = document?.draft()
    const prompt = tr(document?.dirty() ? "deleteDraft" : "deleteProfile", { name })
    if (!await confirm(tr("confirmTitle"), prompt) || !visible() || busy(name) ||
        documentFor(name) !== document || document?.draft() !== draft || model.configs().length <= 1) return
    if (await model.removeConfig(name) && documentFor(name) === document) forget(name)
  }
  return { busy, remove }
}
