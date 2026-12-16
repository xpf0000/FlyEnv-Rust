import type { MCPHttpClientFlag } from "./McpSnippets"

// Trusted providers use the host's existing MCP module, without initializing
// its settings page or taking ownership of the server lifecycle.
type ConnectionSettings = {
  host: string
  port: number
  token: string
  allowRemote: boolean
  enabledTools: string[]
}
export interface McpConnection {
  getConfig(): Promise<ConnectionSettings>
  status(): Promise<{ running: boolean }>
  start(): Promise<{ running: boolean }>
  enableTools(names: string[]): Promise<ConnectionSettings>
  bridgePath(): Promise<string>
  register(client: MCPHttpClientFlag, settings?: {serverUrl:string, token:string}): Promise<boolean>
  buildHttpClientConfigSnippet(client: MCPHttpClientFlag, url: string, token: string): string
  buildStdioClientConfigSnippet(path: string, url: string, token: string): string
  refresh(): void
}

let provider: McpConnection | undefined
export function provideMcpConnection(value: McpConnection) {
  provider = value
}
export function mcpConnection() {
  if (!provider) throw new Error("service_unavailable")
  return provider
}
