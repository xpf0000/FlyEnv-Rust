import { Clipboard } from "nsh"
import { mcpConnection } from "../../../../bridge/McpConnection"
import { notify } from "../../../../core/Notification"
import { locale } from "../../../../lang"
import { type MCPHttpClientFlag, getMcpServerUrl } from "../../../../bridge/McpSnippets"
import type { MemoryResult } from "../../shared"
import { MemoryT as T } from "../lang"
import { callMemory, reactiveBind } from "../manager"
import { MemoryConnectController, type ConnectSettings } from "./connect-controller"
import { createConnectRequest } from "./connect-request"
import { MEMORY_CONNECT_TOOLS, prepareMemoryService } from "./connect-service"

async function dispatch(command: string, args: unknown[]) {
  switch (command) {
    case "mcp:getConfig":
      // The macOS MCP provider always serves HTTP. stdio uses its bridge.
      return { ...await mcpConnection().getConfig(), transport: { http: true } }
    case "mcp:status": return mcpConnection().status()
    case "mcp:start": return mcpConnection().start()
    case "mcp:setToolsEnabled":
      return mcpConnection().enableTools(MEMORY_CONNECT_TOOLS)
    case "mcp:getBridgePath": return mcpConnection().bridgePath()
    case "mcp:oneClick": return mcpConnection().register(args[0] as MCPHttpClientFlag, args[1] as ConnectSettings)
    case "installRules": return callMemory("installRules", ...args)
    default: throw new Error("service_unavailable")
  }
}

// The native bridge resolves once. Detach the observer on timeout, without
// aborting or replaying an already-dispatched client configuration write.
type Listener = (key: string, response: { code: number; data?: unknown }) => void
const listeners = new Map<string, Listener>()
const request = createConnectRequest({
  sendSensitive(command, ...args) {
    const key = crypto.randomUUID()
    return { key, then(listener) {
      listeners.set(key, listener)
      void dispatch(command, args).then(
        data => listeners.get(key)?.(key, { code: 0, data }),
        () => listeners.get(key)?.(key, { code: 1 })
      )
    } }
  },
  off(key) { listeners.delete(key) }
})

export const MemoryConnectManager = reactiveBind(new MemoryConnectController({
  prepareService: async () => {
    try { return await prepareMemoryService(request) }
    finally { mcpConnection().refresh() }
  },
  readSettings: async () => {
    const config = await request("mcp:getConfig")
    if (!Number.isInteger(config?.port) || typeof config?.token !== "string") throw new Error("config_unavailable")
    return { serverUrl: getMcpServerUrl(config), token: config.token }
  },
  readStatus: async () => {
    const [config, status] = await Promise.all([request("mcp:getConfig"), request("mcp:status")])
    return status?.running === true && config?.transport?.http === true &&
      MEMORY_CONNECT_TOOLS.every(name => config.enabledTools?.includes(name))
  },
  configure: async (client,settings) => {
    try { return { success: await request<boolean>("mcp:oneClick", [client,settings], 60_000) } }
    catch (error) {
      return { success: false, errorCode: error instanceof Error && error.message === "operation_unknown"
        ? "client_config_unknown" : "client_config_failed" }
    }
  },
  installRules: async (client, path) => {
    const args = [client, locale() === "zh-CN" ? "zh" : "en", ...(path === undefined ? [] : [path])]
    const result = await request<MemoryResult<{ path: string; unchanged?: boolean }>>("installRules", args)
    if (result?.outcome !== "success" || typeof result.data?.path !== "string")
      throw new Error(result?.error_code ?? "rules_unavailable")
    return result.data
  },
  snippet: async (transport, settings) => {
    if (transport === "http") return mcpConnection().buildHttpClientConfigSnippet("claudeCode", settings.serverUrl, settings.token)
    const path = await request<string>("mcp:getBridgePath")
    if (!path) throw new Error("bridge_unavailable")
    return mcpConnection().buildStdioClientConfigSnippet(path, settings.serverUrl, settings.token)
  },
  copy: async text => {
    if (await Clipboard.writeText(text) === "failed") throw new Error("clipboard_unavailable")
  },
  rules: () => callMemory<string>("rules", locale() === "zh-CN"),
  notify: (type, key) => notify(undefined, T(key), type === "error")
}), ["operations", "projectOperations", "snippets", "feedback", "snippetBusy", "snippetErrors", "serviceReady", "busy"])
