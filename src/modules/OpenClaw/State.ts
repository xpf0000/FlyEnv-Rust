import { signal } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { GatewayCommand } from "../../components/AiGateway/Actions"
import type { createManagedTask } from "../../components/Terminal/ManagedTask"
import { fail, notify } from "../../core/Notification"
import type { ConfigPath, Gateway, Operations } from "./Wire"

export type OpenClawState = ReturnType<typeof createState>
export function createState(current: () => boolean, client: ModuleClient<Installation, Operations>, task: ReturnType<typeof createManagedTask>) {
  const version = signal<string | null>(null)
  const gateway = signal<Gateway | null>(null)
  const config = signal<ConfigPath | undefined>(undefined)
  const loading = signal(false)
  const installed = () => !!version()
  const ready = () => installed() && !!gateway()?.installed
  const running = () => !!gateway()?.running
  const busy = () => loading() || task.active()
  let pending: Promise<boolean> | undefined

  function refresh(force = true): Promise<boolean> {
    if (pending) return pending
    if (!current() || busy()) return Promise.resolve(false)
    loading.set(true)
    return pending = Promise.allSettled([
      client.specific("checkInstalled", { force }),
      client.specific("gatewayStatus", { force }),
      client.specific("getConfigPath", {}),
    ]).then(([probe, status, files]) => {
      if (!current()) return false
      if (probe.status === "fulfilled") version.set(probe.value)
      else { version.set(null); fail(probe.reason) }
      if (files.status === "fulfilled") config.set(files.value[0])
      else fail(files.reason)
      if (status.status === "fulfilled") gateway.set(status.value)
      else {
        gateway.set(null)
        if (installed()) fail(status.reason)
      }
      if (version() === "") gateway.set(null)
      return probe.status === "fulfilled" && files.status === "fulfilled" && (!installed() || status.status === "fulfilled")
    }).finally(() => { pending = undefined; loading.set(false) })
  }

  async function toggle() {
    if (!current() || busy() || !ready()) return
    loading.set(true)
    try {
      const next = await client.specific("setGateway", { running: !running() })
      if (current()) gateway.set(next)
    } catch (error) {
      if (!current()) return
      if (error instanceof Error && "code" in error && error.code === "start") notify("openclaw.common.gateway.startFailed", undefined, true)
      else fail(error)
      try {
        const status = await client.specific("gatewayStatus", { force: false })
        if (current()) gateway.set(status)
      } catch { if (current()) gateway.set(null) }
    } finally { loading.set(false) }
  }

  function start(action: "install" | "installGateway" | "command", item: string, needRefresh: boolean) {
    if (!current() || busy()) return
    task.start(size => client.specific("openTerminal", {
      action, item, terminal: { ...size, confirmed: !size.resumeOnly },
    }), () => { if (needRefresh) void refresh() })
  }
  function command(item: GatewayCommand) {
    if (ready()) start("command", item.label, !!item.needRefresh)
  }
  const service = {
    running, disabled: () => busy() || !ready(),
    disabledReason: () => busy() ? "busy" : version() === "" ? "installFirst" :
      version() === null || !gateway() ? "serviceStatusUnavailable" :
      !gateway()?.installed ? "openclaw.openclaw.gatewayNotInstalled" : undefined,
    toggle: () => void toggle(),
  }
  return {
    client, task, version, gateway, config, loading, installed, ready, running, busy, refresh, service, command,
    install: () => { if (version() === "") start("install", "", true) },
    installGateway: () => { if (installed() && gateway()?.installed === false) start("installGateway", "", true) },
  }
}
