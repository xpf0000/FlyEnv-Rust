import { signal } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { createManagedTask } from "../../components/Terminal/ManagedTask"
import { fail, notify } from "../../core/Notification"
import type { ConfigPath, Operations } from "./Wire"

export type HermesState = ReturnType<typeof createState>
export function createState(current: () => boolean) {
  const client = new ModuleClient<Installation, Operations>("hermes")
  const task = createManagedTask("hermes", current, () => "Hermes", "hermes-task", "hermes-terminal")
  const version = signal("")
  const files = signal<ConfigPath[]>([])
  const running = signal(false)
  const loading = signal(false)
  const installed = () => version().length > 0
  let pending: Promise<boolean> | undefined

  function refresh(force = true): Promise<boolean> {
    if (pending) return pending
    if (!current() || loading() || task.active()) return Promise.resolve(false)
    loading.set(true)
    return pending = Promise.allSettled([
      client.specific("checkInstalled", { force }),
      client.specific("gatewayStatus", {}),
      client.specific("getConfigPath", {}),
    ]).then(([probe, gateway, config]) => {
      if (!current()) return false
      if (probe.status === "fulfilled") version.set(probe.value)
      else fail(probe.reason)
      if (gateway.status === "fulfilled") running.set(gateway.value.running)
      else if (installed()) fail(gateway.reason)
      if (config.status === "fulfilled") files.set(config.value)
      else fail(config.reason)
      return probe.status === "fulfilled" && config.status === "fulfilled"
    }).finally(() => { pending = undefined; loading.set(false) })
  }
  const disabled = () => loading() || !installed() || task.active()
  async function toggle() {
    if (!current() || disabled()) return
    loading.set(true)
    try {
      const result = await client.specific("setGateway", { running: !running() })
      if (current()) {
        running.set(result.running)
        if (result.running) notify("hermes.common.gateway.running")
      }
    } catch (error) {
      if (!current()) return
      if (error instanceof BackendError && error.code === "start") notify("hermes.common.gateway.startFailed", undefined, true)
      else fail(error)
      try {
        const state = await client.specific("gatewayStatus", {})
        if (current()) running.set(state.running)
      } catch { /* Retain the last known state until refresh. */ }
    } finally { loading.set(false) }
  }
  function start(action: "install" | "command" | "deleteSession" | "installSkill", item: string, after: () => void) {
    if (loading() || !current()) return
    task.start(size => client.specific("openTerminal", {
      action, item, terminal: { ...size, confirmed: !size.resumeOnly },
    }), after)
  }
  return { client, current, task, version, files, running, loading, refresh, installed, start,
    service: { running, disabled, disabledReason: () => loading() || task.active() ? "busy" : !installed() ? "installFirst" : undefined,
      toggle: () => void toggle() } }
}
