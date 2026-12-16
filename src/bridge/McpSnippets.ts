export type MCPHttpClientFlag =
  'claudeCode' | 'codex' | 'openCode' | 'kimi' | 'antigravity' | 'copilotCli'

type MCPServerUrlOptions = {
  host?: string
  port: number
  allowRemote: boolean
}

function effectiveHost(host: string | undefined, allowRemote: boolean): string {
  if (!allowRemote) {
    return '127.0.0.1'
  }
  if (!host || host === '0.0.0.0' || host === '::' || host === '[::]') {
    return '127.0.0.1'
  }
  return host.includes(":") && !host.startsWith("[") ? "[" + host + "]" : host
}

export function getMcpServerUrl(options: MCPServerUrlOptions): string {
  return `http://${effectiveHost(options.host, options.allowRemote)}:${options.port}`
}
