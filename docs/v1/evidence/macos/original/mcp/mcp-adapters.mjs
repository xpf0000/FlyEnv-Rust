import { reactive } from "vue"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { AppModuleSetup } from "./src/render/core/Module"
export { nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
const packs = import.meta.glob(
  "./src/lang/{en,zh}/{base,common,menu,conf,log,host,service,util,versionmanager,mcp}.json",
  { eager: true, import: "default" },
)
export function I18nT(key, params = {}) {
  const [group, ...parts] = key.split(".")
  const name = group
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + name + ".json"]
  const text = parts.reduce((v, k) => v?.[k], pack) ?? translate(key)
  return text.replace(/\{(\w+)\}/g, (whole, n) => params[n] ?? whole)
}
const query = new URLSearchParams(location.search)
const flag = query.get("module")
const store = reactive(baseStore())
store.currentPage = "/" + flag
store.config.setup.common = { showItem: {} }
store.config.setup.proxy = { on: false }
export const AppStore = () => store
export { BrewStore } from "./fixture-adapters.mjs"
const block = () => {
  throw Error("Outside offline capture")
}
store.versionInitiated = true
import { MCP_BUILTIN_RUNTIME_TOOLS } from "./src/shared/mcpRuntimeCatalog"
import { MCP_DEFAULT_ENABLED_TOOLS, MCP_DEFAULT_APPROVAL } from "./src/shared/mcpToolCatalog"

export const AppI18n = () => ({ global: { locale: document.documentElement.lang } })
store.versionInitiated = true
const record = (window.mcpProbe = {
  requests: [], clients: [], copies: [], writes: [], opens: [], errors: [],
  logExists: true, running: false, showPlugins: false, watcherCount: 0,
})
window.addEventListener("unhandledrejection", e => record.errors.push(String(e.reason)))
const tool = {
  pluginId: "example.notes", pluginName: "Example Notes",
  description: "Example tool",
  descriptionI18n: { en: "List example entries.", zh: "列出示例记录。" },
}
const plugins = [
  { ...tool, name: "example_notes_list", risky: false, readOnly: true },
  { ...tool, name: "example_notes_add", risky: true, readOnly: false,
    descriptionI18n: { en: "Create an example entry.", zh: "新建一条示例记录。" } },
]
const config = {
  host: "127.0.0.1", port: 7682, token: "example-only-not-a-live-token",
  approval: { ...MCP_DEFAULT_APPROVAL }, enabledTools: [...MCP_DEFAULT_ENABLED_TOOLS],
  allowRemote: false, allowedOrigins: [], autoStart: false, independentService: false,
}
const audit = fixtureRoot + "/server/mcp/audit.log"
const bridge = fixtureRoot + "/server/mcp/flyenv-mcp-stdio.mjs"
const logEntry = (second, tool, args = {}, error) =>
  JSON.stringify({ time: "2026-01-01T00:00:0" + second + ".000Z", tool, args, success: !error, error }) + "\n"
let content = logEntry(1,"list_services") + logEntry(2,"service_status",{ flag:"php" }) +
  logEntry(3,"start_service",{ flag:"php" }, "User declined")
const checked = p => { if (p !== audit) block() }
export const fs = {
  async existsSync(p) { checked(p); return record.logExists },
  async readFile(p) { checked(p); if (record.readFailure) throw Error("Denied"); return content },
  async writeFile(p,data) {
    checked(p)
    if (data !== "") block()
    if (record.writeFailure) throw Error("Read-only preview")
    content = ""
    record.writes.push("clear")
  },
}
let notify = null
record.append = () => {
  content += logEntry(4,"list_sites")
  notify()
}
export class FileWatcher {
  constructor(p,cb) { checked(p); notify = cb; record.watcherCount++ }
  close() { notify = null; record.watcherCount-- }
}
export const clipboard = { async writeText(text) {
  if (!text || !text.includes(config.token)) block()
  record.copies.push(text.includes("flyenv-mcp-stdio") ? "stdio" : "http")
} }
export const shell = { async showItemInFolder(p) { checked(p); record.opens.push("audit") } }
const clone = value => JSON.parse(JSON.stringify(value))
function respond(channel, args) {
  const [arg, on] = args
  const ok = data => ({code: 0, data: clone(data)})
  const fail = msg => ({code: 1, msg})
  if (channel.startsWith("app-fork:") && channel !== "app-fork:tools") {
    const [method, server, type, url, token] = args
    if (method !== "addMcp" || server !== "flyenv" || url !== "http://127.0.0.1:7682" || token !== config.token) block()
    record.clients.push([channel.slice(9), type])
    if (record.clientError) return fail("client_config_failed")
    return ok(true)
  }
  switch (channel) {
    case "mcp:status": return ok({running:record.running})
    case "mcp:getConfig": return ok(config)
    case "mcp:getBridgePath": return ok(bridge)
    case "mcp:getAuditLogFile": return record.pathError ? fail("missing") : ok(audit)
    case "mcp:listTools": return ok([...MCP_BUILTIN_RUNTIME_TOOLS, ...(record.showPlugins ? plugins : [])])
    case "mcp:start":
      if (record.startError) return fail("EADDRINUSE 127.0.0.1:7682")
      record.running = true
      return ok(true)
    case "mcp:stop":
      if (record.stopError) return fail("Stop failed")
      record.running = false
      return ok(true)
    case "mcp:setToolsEnabled":
      if (record.toolError) return fail("failed")
      config.enabledTools = [...new Set([...config.enabledTools.filter(n=>!arg.includes(n)), ...(on ? arg : [])])]
      record.writes.push({toggle:arg,enabled:on})
      return ok({enabledTools:config.enabledTools})
    case "mcp:setConfig":
      if (arg.allowedOrigins?.some(s=>s.includes("/invalid"))) return fail("mcp.invalidBrowserOrigin")
      if (arg.approval) Object.assign(config.approval, arg.approval)
      else Object.assign(config,arg)
      record.writes.push(arg.token ? {regenerated:arg.token.length} : arg)
      return ok(config)
    case "app-fork:tools":
      if (arg !== "readFileByRoot" || on !== audit) block()
      return record.rootError ? fail("denied") : ok(content+logEntry(5,"list_config_files"))
    default: throw Error("Unexpected IPC " + channel)
  }
}
let seq = 0
function send(channel,...args) {
  const key = "fixture-" + ++seq
  record.requests.push(channel)
  return { key, then(done) {
    const finish = () => queueMicrotask(()=>done(key,respond(channel,args)))
    if (record.hold === channel) {
      record.resume = () => { record.hold = ""; delete record.resume; finish() }
    } else finish()
    return {catch() {}}
  }}
}
export default { send, sendSensitive:send, off(){}, push:block, on:block }
