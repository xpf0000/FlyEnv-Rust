import { expect, test } from "nsh/test"
import { notices } from "../../src/core/Notification"
import { createState } from "../../src/modules/MCP/State"
import { buildHttpClientConfigSnippet, buildStdioClientConfigSnippet, getMcpServerUrl } from "../../src/modules/MCP/Snippets"
import { groupMcpTools, resolveMcpToolGroup } from "../../src/modules/MCP/toolGroups"
import type { Config, Tool } from "../../src/modules/MCP/Wire"

const config: Config = {
  autoStart: true, independentService: true, token: "fixture", host: "127.0.0.1", port: 7682,
  allowRemote: false, allowedOrigins: [], maskSecrets: false, enabledTools: ["list_services"],
  approval: [{ name: "start_service", policy: "confirm" }],
}

function model(specific: (op: string, args: unknown) => Promise<unknown>) {
  return createState(() => true, { specific } as Parameters<typeof createState>[1])
}

test("MCP prewarm reads state only. Group control skips an independent service. Manual control preserves both preferences", async () => {
  const calls: string[] = []
  const state = model(async op => {
    calls.push(op)
    if (op === "getConfig") return config
    return { running: op === "start" }
  })
  expect(await state.initialize()).toBe(true)
  expect(await state.groupControl("start")).toBe(true)
  expect(calls).toEqual(["getConfig", "status"])
  const first = state.control(true)
  expect(await state.control(true)).toBe(false)
  expect(await first).toBe(true)
  expect(state.service.running()).toBe(true)
  expect(await state.groupControl("stop")).toBe(true)
  expect(state.service.running()).toBe(true)
  expect(await state.control(false)).toBe(true)
  expect(state.config()).toEqual(config)
  expect(calls).toEqual(["getConfig", "status", "start", "stop"])
  state.dispose()
})

test("MCP serializes tool writes, recovers persisted approval on failure and omits sensitive error details", async () => {
  const calls: string[] = []
  let disk = config
  const state = model(async op => {
    calls.push(op)
    if (op === "getConfig") return disk
    if (op === "setToolsEnabled") return disk = { ...config, enabledTools: [] }
    throw Error("sensitive detail")
  })
  state.config.set(config)
  const first = state.enabled(["list_services"], false)
  const second = state.save({ approval: { name: "start_service", policy: "auto" } })
  expect(await first).toBe(true)
  expect(await second).toBe(false)
  expect(calls).toEqual(["setToolsEnabled", "setConfig", "getConfig"])
  expect(state.config()?.enabledTools).toEqual([])
  expect(state.config()?.approval).toEqual(config.approval)
  expect(JSON.stringify(notices()[0]).includes("sensitive detail")).toBe(false)
  expect(state.saving()).toBe(0)
  state.dispose()
})

test("MCP deduplicates registrations for the same client and releases pending work on disposal", async () => {
  const requests: unknown[] = []
  const state = model(async (op, args) => {
    requests.push([op, args])
    return new Promise<boolean>(() => {})
  })
  state.config.set(config)
  const task = state.oneClick("copilotCli")
  await state.oneClick("copilotCli")
  expect(requests).toEqual([["oneClick", { client: "copilotCli" }]])
  expect(state.inUse()).toBe(true)
  state.dispose()
  await task
  expect(state.adding()).toEqual([])
})

test("MCP keeps built-ins first and plugin tools in declaration order, then recovers a removed selection", () => {
  const tool: Tool = {
    name: "list_services", pluginId: "", pluginName: "", readOnly: true, risky: false,
    description: "", descriptionZh: "",
  }
  const list = { ...tool, name: "example_list", pluginId: "example", pluginName: "Notes" }
  const add = { ...list, name: "example_add", risky: true, readOnly: false }
  const groups = groupMcpTools([list, tool, add])
  expect(groups.map(group => group.label)).toEqual(["FlyEnv", "Notes"])
  expect(groups[1].tools).toEqual([list, add])
  expect(resolveMcpToolGroup(groups, "plugin:example")).toBe("plugin:example")
  expect(resolveMcpToolGroup(groupMcpTools([]), "plugin:example")).toBe("builtin")
})

test("MCP emits a bracketed IPv6 client authority", () => {
  expect(getMcpServerUrl({host:"::1", allowRemote:true, port:7682})).toBe("http://[::1]:7682")
})

test("MCP client fragments use the effective address, original key spelling and optional Bearer header", () => {
  const url = "http://127.0.0.1:7682"
  for (const host of ["", "0.0.0.0", "::", "[::]"]) {
    expect(getMcpServerUrl({ ...config, host, allowRemote: true })).toBe(url)
  }
  expect(getMcpServerUrl({ ...config, host: "example.invalid" })).toBe(url)
  const headers = { Authorization: "Bearer fixture" }
  const http = (client: "claudeCode" | "antigravity" | "kimi" | "copilotCli") =>
    JSON.parse(buildHttpClientConfigSnippet(client, url, " fixture ")).mcpServers.flyenv
  expect(http("claudeCode")).toEqual({ type: "http", url, headers })
  expect(http("antigravity")).toEqual({ serverUrl: url, headers })
  expect(http("kimi")).toEqual({ url, headers })
  expect(http("copilotCli")).toEqual({ type: "http", tools: ["*"], url, source: "user", headers })
  expect(JSON.parse(buildHttpClientConfigSnippet("openCode", url, " ")).mcp.flyenv).toEqual({ type: "remote", url })
  expect(buildHttpClientConfigSnippet("codex", url, "fixture")).toBe(
    "\nfeatures.rmcp_client = true\nmcp_servers.flyenv.url = '" + url +
    "'\nmcp_servers.flyenv.http_headers.Authorization = 'Bearer fixture'\n")
  expect(JSON.parse(buildStdioClientConfigSnippet("/example", url, "fixture")).mcpServers.flyenv).toEqual({
    command: "node", args: ["/example"], env: { FLYENV_MCP_URL: url, FLYENV_MCP_TOKEN: "fixture" },
  })
})

test("MCP ignores an outdated config read, status poll, and superseded plugin catalog", async () => {
  let finishConfig!: (cfg: Config) => void
  let finishStatus!: (result: { running: boolean }) => void
  let finishTools!: (tools: Tool[]) => void
  let reads = 0
  const tool = { name: "example", pluginId: "notes", pluginName: "Notes", readOnly: true, risky: false,
    description: "Example", descriptionZh: "示例" }
  const state = model(async op => {
    if (op === "getConfig") return new Promise<Config>(done => { finishConfig = done })
    if (op === "setConfig") return { ...config, autoStart: false }
    if (op === "status") return new Promise<{ running: boolean }>(done => { finishStatus = done })
    if (op === "listTools") return ++reads === 1 ? new Promise<Tool[]>(done => { finishTools = done }) : [tool]
    if (op === "start") return { running: true }
    throw Error(op)
  })
  state.config.set(config)
  const staleConfig = state.configuration()
  const staleTools = state.tools()
  state.tick()
  await state.tools()
  await state.save({ autoStart: false })
  await state.control(true)
  finishStatus({ running: false })
  finishConfig(config)
  finishTools([])
  await Promise.all([staleTools, staleConfig])
  expect(state.running()).toBe(true)
  expect(state.config()?.autoStart).toBe(false)
  expect(state.catalog()).toEqual([tool])
  state.dispose()
})

test("MCP refreshes only changed owners and ignores duplicate and older snapshots", async () => {
  const events: string[] = []
  let revision = 2
  const state = createState(() => true, {
    specific: async (op: string) => op === "getConfig" ? config : {
      running: false,
      changes: [{ module: "hosts", kind: "sites", revision }, { module: "php", kind: "status", revision: 1 }],
    },
  } as unknown as Parameters<typeof createState>[1], change => events.push(change.module + "/" + change.kind))
  for (revision of [2, 2, 1, 3]) await state.initialize()
  expect(events).toEqual(["hosts/sites", "php/status", "hosts/sites"])
  state.dispose()
})
