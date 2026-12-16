// Only in-memory fixtures. No Electron preload, Node API, external service,
// client configuration writes or worker invocation is available here.
import { reactive } from "vue"
import { MEMORY_TYPES } from "./plugins/ai-memory/shared"

const lang = new URLSearchParams(location.search).get("lang")
export const AppI18n = () => ({ global: { locale: lang } })
export const AppModuleTab = reactive({})
export const AsideSetup = () => ({ showItem: true, currentPage: "/ai-memory", nav() {} })
export function reactiveBind(instance) {
  const obj = reactive(instance)
  for (const key of Object.getOwnPropertyNames(Object.getPrototypeOf(obj))) {
    if (key !== "constructor" && typeof obj[key] === "function") obj[key] = obj[key].bind(obj)
  }
  return obj
}
const probe = (window.probe = {
  errors: [],
  requests: [],
  listeners: [],
  mode: "empty",
  calls: false,
  write: null,
  preference: null,
})
window.addEventListener("error", (e) => probe.errors.push(e.message))
window.addEventListener("unhandledrejection", (e) => probe.errors.push(String(e.reason)))
function reject(name) {
  probe.errors.push("Unexpected " + name)
  throw Error(name)
}
export const StorageGetAsync = async () => probe.preference
export const StorageSetAsync = async (_, value) => {
  probe.preference = value
}
const forbidden = new Proxy({}, { get: (_, name) => () => reject(name) })
export const clipboard = forbidden,
  dialog = forbidden,
  fs = forbidden,
  shell = forbidden
export const configureMCPClient = () => reject("client")
export const forkTerminalRequest = () => reject("terminal")
export const MCPSetup = undefined
const id = (n) => "00000000-0000-4000-8000-" + String(n).padStart(12, "0")
const stamp = "2026-11-01T10:30:00.000Z"
const projects = ["Orchard", "Atlas"].map((name, i) => ({
  projectId: id(90 + i),
  name,
  project_path: "/Projects/" + name,
  path_status: i ? "missing" : "available",
}))
const titles = [
  "Review language",
  "Project layout",
  "Release rehearsal",
  "Refresh the index",
  "Deployment notes",
  "Local storage",
  "Query profile",
  "Reading list",
]
const records = Array.from({ length: 24 }, (_, i) => ({
  scope: "global",
  id: id(i + 1),
  type: MEMORY_TYPES[i % 8],
  title: titles[i % 8] + (i < 8 ? "" : " · " + (1 + (i >> 3))),
  summary: "Keep the test workspace separate from the live project.",
  tags: ["project", i % 2 ? "workspace" : "review"],
  topic: "Orchard",
  status: "active",
  pinned: i === 0,
  source: { kind: "document", agent: "Preview", description: "Local fixture" },
  revision: 1,
  created_at: stamp,
  updated_at: stamp,
}))
const ok = (data) => ({ outcome: "success", data })
function reply(command, [method, input, extra, args]) {
  if (command === "plugin:diagnostics" && method === "ai-memory") {
    return probe.calls
      ? ["search", "get", "update"].map((op, i) => ({
          call_id: id(200 + i),
          tool: "flyenv_memory_" + op,
          client: { name: "Preview", source: "self-reported" },
          time: stamp,
          duration_ms: 8 + i,
          outcome: i === 1 ? "failed" : "success",
          ...(i === 1 ? { error_code: "record_unavailable" } : {}),
          request: { scope: "global" },
          response: { outcome: i === 1 ? "failed" : "success" },
        }))
      : []
  }
  if (command === "mcp:getConfig")
    return {
      port: 16181,
      token: "",
      allowRemote: false,
      transport: { http: false },
      enabledTools: [],
    }
  if (command === "mcp:status") return { running: false }
  if (command === "mcp:getBridgePath") return "/Preview/flyenv-mcp-stdio.mjs"
  if (command !== "app-fork:ai-memory") return reject(command)
  if (method === "listProjects") return ok(projects)
  if (method === "runtimeInfo") return ok({ dataRoot: "/Preview/plugin-data/ai-memory" })
  if (method === "inspectRecovery")
    return ok({
      primary: { status: "valid" },
      previous: { status: "valid" },
      projectDirectoryIds: projects.map((p) => p.projectId),
      unmappedProjectIds: [],
      unmappedAfterPreviousRestore: [],
      warnings: [],
    })
  if (method === "universe" || method === "universeForProject") {
    const project = method === "universeForProject"
    const query = (project ? extra : input).queries[0]
    const rows = project
      ? records.slice(0, 5).map((r) => ({ ...r, scope: "project", projectId: input }))
      : records
    const selected = query ? rows.filter((r) => r.title.includes(query)) : rows
    if (input?.project_path === "/Projects/Orchard/tools")
      return ok({
        results: [],
        truncated: false,
        unregistered: true,
        project_candidates: [{ name: "Orchard", project_path: "/Projects/Orchard" }],
      })
    if (probe.mode === "partial")
      return {
        outcome: "partial",
        data: { results: selected, truncated: false },
        warnings: [{ code: "record_corrupt" }],
      }
    if (probe.mode === "error") return { outcome: "failed", error_code: "scope_unavailable" }
    return ok({ results: probe.mode === "empty" ? [] : selected, truncated: false })
  }
  if (method === "get")
    return ok({
      ...records.find((r) => r.id === input.id),
      change_reason: "initial",
      content:
        "### Local notes\n\nReview **project** data before sharing.\n\n- Scope\n- Source\n\n`sample.md`",
    })
  if (method === "store") {
    const encoded = JSON.stringify(input)
    if (probe.write === null) {
      probe.write = encoded
      return { outcome: "unknown", error_code: "response_timeout" }
    }
    if (probe.write !== encoded) return reject("replay mismatch")
    probe.write = "replayed"
    const { request_id, content, ...metadata } = input
    const record = { ...metadata, id: id(25), revision: 1, created_at: stamp, updated_at: stamp }
    records.unshift(record)
    probe.mode = "records"
    return ok({ id: record.id, revision: 1 })
  }
  return reject(method)
}
export default {
  sendSensitive(command, ...args) {
    const key = String(probe.requests.length + 1)
    probe.requests.push([command, command === "app-fork:ai-memory" ? args[0] : ""])
    probe.listeners.push(key)
    const data = reply(command, args)
    return {
      key,
      then(cb) {
        setTimeout(() => cb(key, { code: 0, data: structuredClone(data) }), 20)
      },
    }
  },
  off(key) {
    if (!probe.listeners.includes(key)) return reject("unknown listener")
    probe.listeners.splice(probe.listeners.indexOf(key), 1)
  },
}
