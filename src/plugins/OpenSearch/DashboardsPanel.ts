// FlyEnv c39c72d plugins/opensearch/render/{Index.vue,DashboardsPanel.ts}
import { signal } from "nsh"
import type { Installation, Service } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { notify } from "../../core/Notification"
import { operationError, tr } from "./lang"
import type { Operations } from "./Wire"

export function runningVersion(state: Service | null, rows: Installation[], busy: boolean) {
  if (busy || state?.state !== "running" || state.error || !state.pid || state.pid <= 0 ||
      !Number.isSafeInteger(state.pid) || !state.bin) return
  const row = rows.find(item => item.bin === state.bin)
  if (row?.version && row.installDir) return { version: row.version, bin: state.bin, pid: state.pid, generation: state.generation }
}

// NSH has no browser URL parser. Accept only a literal loopback HTTP authority.
export function isLoopbackUrl(value: unknown) {
  if (typeof value !== "string" || /[\s\\\x00-\x1f\x7f]/.test(value)) return false
  const match = /^http:\/\/(?:127\.0\.0\.1|localhost|\[::1\])(?::([0-9]{1,5}))?(?:[/?#].*)?$/i.exec(value)
  return !!match && (!match[1] || (+match[1] > 0 && +match[1] <= 65535))
}

export function createDashboards(client: ModuleClient<Installation, Operations>,
  running: () => ReturnType<typeof runningVersion>, launch: (url: string) => Promise<{ opened: boolean }>) {
  const opening = signal(false)
  const progress = signal("")
  let operation: Promise<void> | undefined
  let cancel: (() => void) | undefined
  let disposed = false
  function report(message: string) {
    if (disposed) return
    try { notify(undefined, message, true) } catch { /* Optional notice. */ }
  }

  // Each bridge phase owns its own idle deadline, absolute cap and polling loop.
  // Waiting for a progress response must never delay cleanup or a subsequent phase.
  async function phase(run: () => Promise<string>, maximum: number, same: () => boolean) {
    let active = true
    let poll: ReturnType<typeof setTimeout> | undefined
    let idle: ReturnType<typeof setTimeout> | undefined
    let reject!: (error: Error) => void
    const deadline = new Promise<never>((_, fail) => { reject = fail })
    cancel = () => reject(new Error(tr("dashboardsOpenCancelled")))
    const expire = () => {
      reject(new Error(tr("dashboardsReadyTimeout")))
      if (same()) void client.specific("stopDashboards", {}).catch(error => report(String(error)))
    }
    const limit = setTimeout(expire, maximum)
    const arm = () => {
      clearTimeout(idle)
      idle = setTimeout(expire, 120000)
    }
    const update = async () => {
      if (!same()) { cancel?.(); return }
      try {
        const stage = await client.specific("dashboardProgress", {})
        if (active && stage) {
          arm()
          progress.set(tr(stage === "installing" ? "dashboardsInstalling" :
            stage === "starting" ? "dashboardsStarting" : "dashboardsOpening"))
        }
      } catch { /* The operation itself supplies the terminal error. */ }
      if (active) poll = setTimeout(update, 1000)
    }
    arm()
    poll = setTimeout(update, 1000)
    try {
      return await Promise.race([run(), deadline])
    } finally {
      active = false
      clearTimeout(idle)
      clearTimeout(limit)
      clearTimeout(poll)
      cancel = undefined
    }
  }

  function open() {
    if (operation) return operation
    const instance = running()
    if (!instance || disposed) {
      report(tr("dashboardsNoRunningVersion"))
      return Promise.resolve()
    }
    const { bin, pid } = instance
    const same = () => {
      const next = running()
      return !disposed && next?.bin === bin && next.pid === pid && next.generation === instance.generation
    }
    async function perform() {
      const generation = await phase(() => client.specific("prepareDashboards", { bin, pid }), 960000, same)
      if (!same()) return
      if (typeof generation !== "string") throw new Error(tr("dashboardsOpenFailed"))
      const url = await phase(() => client.specific("openDashboards", { bin, pid, generation }), 390000, same)
      if (!same()) return
      if (!isLoopbackUrl(url)) throw new Error(tr("dashboardsOpenFailed"))
      try {
        if (!(await launch(url)).opened) report(tr("dashboardsBrowserOpenFailed"))
      } catch {
        report(tr("dashboardsBrowserOpenFailed"))
      }
    }
    opening.set(true)
    progress.set(tr("dashboardsOpening"))
    operation = perform().catch(error => {
      report(operationError(error, "dashboardsOpenFailed", instance.version))
    }).finally(() => {
      opening.set(false)
      progress.set("")
      operation = undefined
    })
    return operation
  }

  return { opening, progress, open, dispose() { disposed = true; cancel?.() } }
}
