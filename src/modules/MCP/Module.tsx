import { buildHttpClientConfigSnippet, buildStdioClientConfigSnippet } from "./Snippets"
import { signal } from "nsh"
import type { Installation } from "../../bridge"
import { provideMcpConnection } from "../../bridge/McpConnection"
import { ModuleClient } from "../../bridge/ModuleClient"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import { lazyService } from "../../core/Module/LazyService"
import { fail } from "../../core/Notification"
import { ClientConfig } from "./ClientConfig"
import { label } from "./lang"
import { Service } from "./Service"
import { createState, type State } from "./State"
import { Tools } from "./Tools"
import type { Change, Operations } from "./Wire"

export function createMcpModule(changed?: (item: Change) => void) {
  const runtime = signal<State | undefined>(undefined)
  const client = new ModuleClient<Installation, Operations>("mcp")
  provideMcpConnection({
    buildHttpClientConfigSnippet, buildStdioClientConfigSnippet,
    getConfig: () => client.specific("getConfig", {}),
    status: () => client.specific("status", {}),
    start: () => client.specific("start", {}),
    bridgePath: () => client.specific("getBridgePath", {}),
    enableTools: names => client.specific("setToolsEnabled", {names, enabled: true}),
    register: (clientId, settings) => client.specific("oneClick", {
      client: clientId, expectedUrl: settings?.serverUrl, expectedToken: settings?.token,
    }),
    refresh: () => runtime()?.refresh(),
  })
  const definition = lazyService({
    typeFlag: "mcp", moduleType: "ai", label: { en: "FlyEnv MCP Server", zh: "FlyEnv MCP 服务" },
    icon: "mcp", asideIcon: { size: 22, contain: true }, asideIndex: 106,
    isService: true, isTray: true, platforms: ["macOS"], capabilities: ["service", "logs"],
  }, current => {
    const state = createState(current, client, changed)
    runtime.set(state)
    const tab = signal("service")
    const tabs = [
      { id: "service", title: () => label("service"), page: () => <Service state={state} /> },
      { id: "clientConfig", title: () => label("clientConfig"), page: () => <ClientConfig state={state} /> },
      { id: "tools", title: () => label("tools"), page: () => <Tools state={state} /> },
      { id: "auditLog", title: () => label("auditLog"), page: () =>
        <LogView fileCard editorId="mcp-audit-editor" label={label("auditLog")}
          read={cursor => client.readLog("audit", cursor)} clear={cursor => client.clearConfirmedLog("audit", cursor)}
          reveal={() => client.revealLog("audit")} fail={fail} /> },
    ]
    return {
      page: () => <ModulePage id="mcp-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      initialize: state.initialize, service: state.service, groupControl: state.groupControl,
      monitor: () => state.running() || state.offline(), tick: state.tick, inUse: state.inUse,
      dispose: () => { state.dispose(); runtime.set(undefined) },
    }
  })
  return {
    ...definition,
    refreshToolCatalog: () => runtime()?.refreshToolCatalog() ?? Promise.resolve(),
    prewarm: () => { void definition.initialize?.() },
    participatesInGroup: () => !runtime()?.config()?.independentService,
  }
}
