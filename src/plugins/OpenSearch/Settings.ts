// FlyEnv c39c72d plugins/opensearch/render/{store.ts,LocalTLS.ts,Config.vue}
import { signal } from "nsh"
import type { Installation, Service } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { DocumentController } from "../../core/Module/DocumentController"
import { messageError, messageSuccess, messageWarning, showHelperNotice } from "../../core/Notification"
import { operationError, tr } from "./lang"
import type { LocalTlsResult, Operations, Target } from "./Wire"

export type Client = ModuleClient<Installation, Operations>
export type Runtime = {
  current(): Installation | undefined
  service(): Service | null
  serviceBusy(): boolean
  restartSaved: Client["restartSaved"]
  beginConfigEditor(): void
  serviceErrorReported(error: unknown, response?: Service): void
  refreshAfterService(): Promise<boolean>
}

export function normalizeOpenSearchPath(path?: string) {
  return (path ?? "").trim().replaceAll("\\", "/").replace(/\/+/g, "/").replace(/\/$/, "")
}

function report(error: unknown) {
  showHelperNotice(() => messageError(error, ""))
}

export function createSettings(client: Client, list: Runtime, confirmRestart: () => Promise<boolean>) {
  const caCert = signal(""), caKey = signal("")
  const tlsApplying = signal(false)
  const result = signal<(LocalTlsResult & { path: string }) | null>(null)
  let initialized = false, disposed = false
  // Only the inputs belong to the current Config page. The running operation
  // and the result for each installation survive a top-level tab change.
  function enterConfig() {
    initialized = false
    caCert.set("")
    caKey.set("")
  }
  let operation: Promise<boolean> | undefined
  let cancel: (() => void) | undefined
  const defaults = (target: Target) => {
    if (initialized) return
    initialized = true
    caCert.set(target.caCert)
    caKey.set(target.caKey)
  }
  const paths = new Map<string, ReturnType<typeof createPath>>()
  function createPath(path: string, cached: boolean) {
    const dev = signal(cached), applying = signal(false)
    let revision = 0
    async function refresh(bin: string) {
      if (disposed || !path || applying() || tlsApplying()) return
      const token = ++revision
      const enabled = await client.specific("fetchDevModeState", { bin }).catch(() => undefined)
      if (!disposed && token === revision && enabled !== undefined) dev.set(enabled)
    }
    return { path, dev, applying, refresh, invalidate() { revision++ } }
  }
  function settings(row: Installation, cached: boolean) {
    const path = normalizeOpenSearchPath(row.installDir)
    let state = paths.get(path)
    if (!state) {
      state = createPath(path, cached)
      paths.set(path, state)
    }
    return state
  }
  function selected(row: Installation) {
    const active = list.current()
    return !disposed && active?.bin === row.bin && !!row.bin && !!normalizeOpenSearchPath(row.installDir) &&
      normalizeOpenSearchPath(active.installDir) === normalizeOpenSearchPath(row.installDir)
  }
  function running(row: Installation) {
    const state = list.service()
    return list.serviceBusy() || (state?.bin === row.bin &&
      (state.state === "running" || state.state === "starting" || state.state === "stopping"))
  }
  function bind(row: Installation, document: DocumentController, cached = false) {
    const { bin } = row
    const state = settings(row, cached)
    const blocked = () => !selected(row) || state.applying() || tlsApplying() || document.saving() || document.loading()
    const tlsDisabled = () => blocked() || running(row) || !caCert() || !caKey()
    const tlsResult = () => result()?.path === state.path ? result() : null
    const refresh = () => state.refresh(bin)
    async function apply(enable: boolean) {
      if (!selected(row)) return report(tr("devModeNoVersion"))
      if (blocked()) return
      state.applying.set(true)
      state.invalidate()
      const before = list.service()
      try {
        const enabled = await client.specific("applyDevMode", { bin, enable })
        if (disposed) return
        state.dev.set(enabled)
        if (!document.dirty()) await document.load()
        if (disposed) return
        if (!enable) showHelperNotice(() => messageWarning("opensearch.devModeDisableAdminTip", ""))
        showHelperNotice(() => messageSuccess("opensearch.devModeRestartTip"))
        if (!selected(row) || !running(row) || !(await confirmRestart())) return
        const target = list.service()
        if (!selected(row) || list.serviceBusy() || before?.bin !== bin || target?.bin !== bin ||
          target.state !== "running" || target.generation !== before.generation) return
        let restarted: Service | undefined
        try {
          restarted = await list.restartSaved(bin, target.generation)
          if (restarted.state !== "running" || restarted.bin !== bin) throw Error(restarted.error || tr("devModeRestartTip"))
        } catch (error) {
          if (!disposed) list.serviceErrorReported(error, restarted)
          throw error
        } finally {
          if (!disposed) await list.refreshAfterService()
        }
      } catch (error) {
        if (!disposed) report(error)
      } finally {
        state.applying.set(false)
      }
    }

    function configure() {
      if (operation) return operation
      if (tlsDisabled()) {
        report(tr("tlsStopFirst"))
        return Promise.resolve(false)
      }
      const input = { bin, caCert: caCert(), caKey: caKey() }
      state.invalidate()
      tlsApplying.set(true)
      result.set(null)
      async function write() {
        let timer: ReturnType<typeof setTimeout> | undefined
        const timeout = new Promise<never>((_, reject) => {
          cancel = () => reject(new Error(tr("tlsTimeout")))
          timer = setTimeout(cancel, 120000)
        })
        try {
          const value = await Promise.race([client.specific("configureLocalTLS", input), timeout])
          if (disposed) return false
          result.set({ ...value, path: state.path })
          showHelperNotice(() => messageSuccess("opensearch.tlsConfigured"))
          return true
        } catch (error) {
          if (!disposed) report(operationError(error, "tlsFailed"))
          return false
        } finally {
          clearTimeout(timer)
          cancel = undefined
        }
      }
      operation = write().then(success => {
        operation = undefined
        tlsApplying.set(false)
        if (success && !disposed) {
          if (!document.dirty()) void document.load()
          void refresh()
        }
        return success
      })
      return operation
    }
    async function openDirectory() {
      const value = tlsResult()
      if (!value || !selected(row)) return
      try {
        if (!await client.specific("openTlsDirectory", { bin, directory: value.directory })) throw Error(value.directory)
      } catch (error) { if (!disposed) report(error) }
    }
    return { dev: state.dev, refresh, apply, blocked, tlsDisabled, tlsResult, configure, openDirectory }
  }
  return {
    caCert, caKey, enterConfig, defaults, bind, tlsApplying,
    busy: () => tlsApplying() || [...paths.values()].some(state => state.applying()),
    dispose() { disposed = true; cancel?.(); paths.clear() },
  }
}
