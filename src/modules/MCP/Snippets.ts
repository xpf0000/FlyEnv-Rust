import type { MCPHttpClientFlag } from "../../bridge/McpSnippets"
export { getMcpServerUrl, type MCPHttpClientFlag } from "../../bridge/McpSnippets"
// Source: FlyEnv c39c72d src/shared/mcpClientConfig.ts. Codex emits three
// fixed dotted TOML keys in the same order as j-toml, without a Node runtime.
function optionalBearerHeaders(token: string) {
  const value = token.trim()
  return value ? { Authorization: 'Bearer ' + value } : undefined
}

function toml(value: string) {
  return /['\x00-\x1f\x7f]/.test(value) ? JSON.stringify(value) : "'" + value + "'"
}

export function buildHttpClientConfigSnippet(
  client: MCPHttpClientFlag,
  url: string,
  token: string
): string {
  const headers = optionalBearerHeaders(token)

  if (client === 'codex') {
    const lines = ["", "features.rmcp_client = true", "mcp_servers.flyenv.url = " + toml(url)]
    if (headers) lines.push("mcp_servers.flyenv.http_headers.Authorization = " + toml(headers.Authorization))
    return lines.join("\n") + "\n"
  }

  if (client === 'openCode') {
    return JSON.stringify(
      {
        mcp: {
          flyenv: {
            type: 'remote',
            url,
            ...(headers ? { headers } : {})
          }
        }
      },
      null,
      2
    )
  }

  if (client === 'kimi') {
    return JSON.stringify(
      {
        mcpServers: {
          flyenv: {
            url,
            ...(headers ? { headers } : {})
          }
        }
      },
      null,
      2
    )
  }

  if (client === 'antigravity') {
    return JSON.stringify(
      {
        mcpServers: {
          flyenv: {
            serverUrl: url,
            ...(headers ? { headers } : {})
          }
        }
      },
      null,
      2
    )
  }

  if (client === 'copilotCli') {
    return JSON.stringify(
      {
        mcpServers: {
          flyenv: {
            tools: ['*'],
            type: 'http',
            url,
            source: 'user',
            ...(headers ? { headers } : {})
          }
        }
      },
      null,
      2
    )
  }

  return JSON.stringify(
    {
      mcpServers: {
        flyenv: {
          type: 'http',
          url,
          ...(headers ? { headers } : {})
        }
      }
    },
    null,
    2
  )
}

export function buildStdioClientConfigSnippet(
  bridgePath: string,
  url: string,
  token: string
): string {
  return JSON.stringify(
    {
      mcpServers: {
        flyenv: {
          command: 'node',
          args: [bridgePath],
          env: {
            FLYENV_MCP_URL: url,
            FLYENV_MCP_TOKEN: token
          }
        }
      }
    },
    null,
    2
  )
}
