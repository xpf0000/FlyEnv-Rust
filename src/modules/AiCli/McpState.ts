import { signal } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { notify } from "../../core/Notification"
import type { AiCliId } from "./Catalog"
import type { McpAdd, McpItem, Operations } from "./Wire"

export const transports: Record<AiCliId, string[]> = {
  kimi: ["http", "sse"],
  claudeCode: ["stdio", "http", "sse"],
  codex: ["stdio", "http"],
  openCode: ["local", "remote"],
  antigravity: ["stdio", "http"],
  copilotCli: ["stdio", "http"],
}

export function acceptsToken(id: AiCliId, type: string) {
  return id === "kimi" || (id !== "claudeCode" && type === "http")
}

export function submission(id: AiCliId, form: McpAdd): McpAdd | undefined {
  const name = form.name.trim()
  const commandOrUrl = form.commandOrUrl.trim()
  if (!name || !commandOrUrl || !transports[id].includes(form.type)) return
  return { name, type: form.type, commandOrUrl, token: acceptsToken(id, form.type) ? form.token.trim() : "" }
}

// One setup.ts equivalent per CLI. Reopening the tab during an operation
// reuses its pending read or the refresh following its committed write.
export function createMcpState(id: AiCliId, client: ModuleClient<Installation, Operations>, current: () => boolean) {
  const rows = signal<McpItem[]>([])
  const loading = signal(false)
  const writing = signal(false)
  const inUse = () => loading() || writing()
  let disposed = false
  const active = () => !disposed && current()
  const failed = () => notify("operationFailed", undefined, true)

  async function refresh() {
    if (!active() || inUse()) return
    loading.set(true)
    try {
      const items = await client.specific("listMcp", {})
      if (active()) rows.set(items)
    } catch {
      if (active()) failed()
    } finally {
      if (!disposed) loading.set(false)
    }
  }

  async function mutate(request: McpAdd | string) {
    if (!active() || inUse()) return false
    writing.set(true)
    try {
      const ok = typeof request === "string"
        ? await client.specific("removeMcp", { name: request })
        : await client.specific("addMcp", request)
      if (!active()) return false
      if (!ok) {
        failed()
        return false
      }
      if (typeof request === "string") rows.set(rows().filter(item => item.name !== request))
      notify("success")
    } catch {
      if (active()) failed()
      return false
    } finally {
      if (!disposed) writing.set(false)
    }
    void refresh()
    return true
  }

  return {
    id, rows, loading, inUse, writing, refresh, active,
    add(form: McpAdd) {
      const request = submission(id, form)
      return request ? mutate(request) : Promise.resolve(false)
    },
    remove: (name: string) => mutate(name),
    dispose() { disposed = true; rows.set([]) },
  }
}

export type McpState = ReturnType<typeof createMcpState>
