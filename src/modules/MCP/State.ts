import { signal } from "nsh"
import { AlertDialog } from "nsh/base"
import { label } from "./lang"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { notify } from "../../core/Notification"
import type { MCPHttpClientFlag } from "./Snippets"
import type { Change, Config, Operations, Patch, Status, Tool } from "./Wire"

type Client = ModuleClient<Installation, Operations>
export type State = ReturnType<typeof createState>

// setup.ts has distinct lifetimes for server state, settings, the tool list and
// one-click CLI writes. A late success in one channel cannot supersede another.
export function createState(current: () => boolean, client: Client, changed?: (item: Change) => void) {
  const config = signal<Config | undefined>(undefined)
  const catalog = signal<Tool[]>([])
  const bridgePath = signal("")
  const running = signal(false)
  const starting = signal(false)
  const saving = signal(0)
  const adding = signal<MCPHttpClientFlag[]>([])
  const loading = signal(false)
  const offline = signal(false)
  let statusEpoch = 0
  let configEpoch = 0
  let toolsEpoch = 0
  let statusPending = false
  let queue = Promise.resolve(true)
  let disposed = false
  const live = () => !disposed && current()
  const timers = new Map<ReturnType<typeof setTimeout>, () => void>()
  function limit<T>(work: Promise<T>, ms: number): Promise<T> {
    return new Promise((resolve, reject) => {
      const expire = () => { timers.delete(timer); reject(new Error("timeout")) }
      const timer = setTimeout(expire, ms)
      timers.set(timer, expire)
      work.then(resolve, reject).finally(() => { clearTimeout(timer); timers.delete(timer) })
    })
  }
  function report(error?: unknown) {
    if (!live()) return
    if (error instanceof Error && "code" in error && error.code === "portInUse") { notify("portInUse", undefined, true); return }
    const invalidOrigin = error instanceof Error && "code" in error &&
      (error.message === "mcp.invalidBrowserOrigin" || error.code === "mcp.invalidBrowserOrigin")
    // Neither tokens nor client configuration bodies belong in notification history.
    notify(invalidOrigin ? "mcp.invalidBrowserOrigin" : "mcp.fail", undefined, true)
  }
  async function configuration(force = false) {
    if (!live() || (!force && saving())) return false
    const epoch = ++configEpoch
    try {
      const next = await client.specific("getConfig", {})
      if (!live() || epoch !== configEpoch) return false
      config.set(next)
      return true
    } catch (error) {
      if (epoch === configEpoch) report(error)
      return false
    }
  }
  async function tools() {
    if (!live()) return
    const epoch = ++toolsEpoch
    try {
      const next = await limit(client.specific("listTools", {}), 30000)
      if (live() && epoch === toolsEpoch && Array.isArray(next)) catalog.set(next)
    } catch (error) {
      if (epoch === toolsEpoch) report(error)
    }
  }
  const revisions = new Map<string, number>()
  function observe(status: Status) {
    for (const item of status.changes ?? []) {
      const key = item.module + "/" + item.kind
      if ((revisions.get(key) ?? 0) >= item.revision) continue
      changed?.(item)
      revisions.set(key, item.revision)
    }
  }
  async function status() {
    const epoch = ++statusEpoch
    statusPending = true
    try {
      const next = await client.specific("status", {})
      if (!live() || epoch !== statusEpoch) return false
      observe(next)
      running.set(next.running)
      offline.set(false)
      return true
    } catch (error) {
      if (live() && epoch === statusEpoch && !offline()) { offline.set(true); report(error) }
      return false
    } finally { if (epoch === statusEpoch) statusPending = false }
  }
  let bridgeEpoch = 0
  async function bridge() {
    const epoch = ++bridgeEpoch
    bridgePath.set("")
    try {
      const path = await client.specific("getBridgePath", {})
      if (live() && epoch === bridgeEpoch) bridgePath.set(path)
    } catch (error) { report(error) }
  }
  async function initialize() {
    loading.set(true)
    try {
      const settings = configuration()
      const listener = status()
      return (await Promise.all([settings, listener])).every(Boolean)
    } finally { loading.set(false) }
  }
  function write(update: () => Promise<Config>) {
    if (!live() || !config()) return Promise.resolve(false)
    ++configEpoch
    saving.update(count => count + 1)
    queue = queue.then(async () => {
      if (!live()) return false
      try {
        const next = await update()
        if (live()) config.set(next)
        return true
      } catch (error) {
        report(error)
        await configuration(true)
        return false
      }
    }).finally(() => saving.update(count => count - 1))
    return queue
  }
  const save = (patch: Patch) => write(() => client.specific("setConfig", patch))
  const enabled = (names: string[], value: boolean) =>
    write(async () => {
      const next = await limit(client.specific("setToolsEnabled", { names, enabled: value }), 30000)
      if (!Array.isArray(next?.enabledTools)) throw new Error("invalid tool settings")
      return next
    })

  async function control(target: boolean, grouped = false): Promise<boolean> {
    if (!live() || starting() || loading() || !config()) return false
    starting.set(true)
    ++statusEpoch
    statusPending = false
    try {
      if (saving() && !await queue) return false
      if (!live()) return false
      if (grouped && config()?.independentService) return true
      if (offline() && !await status()) return false
      if (target === running()) return true
      const result = target
        ? await limit(client.specific("start", {}), 90000)
        : await client.specific("stop", {})
      if (!live()) return false
      observe(result)
      running.set(result.running)
      if (result.running !== target) { report(); return false }
      notify(target ? "mcp.state.running" : "mcp.stopped")
      return true
    } catch (error) {
      report(error)
      if (live()) await status()
      return false
    } finally { starting.set(false) }
  }
  async function oneClick(flag: MCPHttpClientFlag) {
    if (!live() || !config() || adding().includes(flag)) return
    adding.update(list => [...list, flag])
    try {
      if (saving() && !await queue) return
      if (!live()) return
      const ok = await limit(client.specific("oneClick", { client: flag }), 60000)
      if (live()) notify(ok ? "mcp.success" : "mcp.fail", undefined, !ok)
    } catch (error) {
      if (live()) notify(error instanceof Error && "code" in error && error.code !== "native_error" ? "mcp.fail" : "mcp.unknown", undefined, true)
    } finally { adding.update(list => list.filter(item => item !== flag)) }
  }
  let checkingApproval = false
  async function checkApproval() {
    if (checkingApproval || !running() || !live()) return
    checkingApproval = true
    try {
      const [prompt] = await client.specific("pendingApproval", {})
      if (!prompt || !live() || !running()) return
      let answer = "cancel"
      try {
        const response = await AlertDialog.show({
          title: "FlyEnv MCP",
          description: [label("approvalMessage", { tool: prompt.name }), prompt.detail,
            label("approvalAlwaysTip", { policy: label("approvalAuto") })].filter(Boolean).join("\n\n"),
          closeOnEscape: true,
          actions: [
            { id: "cancel", label: label("approvalCancel"), role: "cancel" },
            { id: "once", label: label("approvalAllowOnce"), role: "destructive" },
            { id: "always", label: label("approvalAlways"), role: "destructive" },
          ],
        })
        if (response.action === "once" || response.action === "always") answer = response.action
      } finally {
        const ok = await client.specific("answerApproval", { id: prompt.id, answer: live() ? answer : "cancel" })
        if (ok && answer === "always" && live()) await write(() => client.specific("getConfig", {}))
      }
    } catch (error) {
      if (live()) report(error)
    } finally { checkingApproval = false }
  }
  function tick() {
    void checkApproval()
    if (!live() || starting() || loading() || statusPending) return
    void status()
  }
  async function refreshToolCatalog() {
    if (!live()) return
    // A plugin change can also update the enabled list. Fetch the catalog
    // independently, but never supersede initial settings or an ongoing write.
    await Promise.all([tools(), queue.then(() => !loading() && configuration())])
  }
  function refresh() {
    if (!live()) return
    if (!starting()) void status()
    // Let a settings write already in progress publish first.
    void queue.then(() => configuration())
  }
  function dispose() {
    disposed = true
    for (const [id, expire] of timers) { clearTimeout(id); expire() }
    timers.clear()
  }
  return {
    client, config, catalog, bridgePath, running, starting, loading, saving, adding, offline,
    initialize, refresh, refreshToolCatalog, configuration, tools, bridge, save, enabled, control, oneClick, tick, dispose,
    service: {
      fetching: starting,
      running, disabled: () => starting() || loading(),
      disabledReason: () => starting() ? "busy" : loading() ? "loading" : undefined,
      toggle: () => { void control(!running()) },
    },
    groupControl: (action: "start" | "stop") => control(action === "start", true),
    inUse: () => running() || starting() || loading() || saving() > 0 || adding().length > 0,
  }
}
