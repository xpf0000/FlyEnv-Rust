// From the FlyEnv-Rust root: node tests/parity/mcp-catalog/compare.cjs
// Optional positional arguments: original FlyEnv repository, Rust snapshot.
// Default mode only reads files. --write explicitly refreshes the snapshot.
const assert = require("node:assert/strict")
const { execFileSync } = require("node:child_process")
const { readFileSync, writeFileSync } = require("node:fs")
const { resolve } = require("node:path")
const vm = require("node:vm")
const args = process.argv.slice(2).filter(s => s !== "--write")
const source = resolve(args[0] ?? "../FlyEnv")
const target = resolve(args[1] ?? "crates/modules/mcp/src/catalog.json")
const rev = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
const ts = require(resolve(source, "node_modules/typescript"))
function original(path) {
  return execFileSync("git", ["-C", source, "show", rev + ":src/" + path + ".ts"], { encoding: "utf8" })
}
function inspect(file, source, bindings = {}) {
  const js = ts.transpileModule(source, {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  }).outputText
  const sandbox = { exports: Object.create(null), ...bindings }
  vm.runInNewContext(js, sandbox, {
    filename: file,
    timeout: 2000,
    contextCodeGeneration: { strings: false, wasm: false },
  })
  return sandbox.exports
}
const metadata = inspect("mcpToolMetadata.ts", original("main/core/mcpToolMetadata"))
const ui = inspect("mcpToolCatalog.ts", original("shared/mcpToolCatalog"))
const policy = inspect("mcpResourcePolicy.ts", original("shared/mcpResourcePolicy"))
// Keep only the three synchronous catalog methods. No Electron, HTTP, transport,
// fork manager, MCPTools instance, server constructor or tool handler is run.
const ast = ts.createSourceFile("MCPServer.ts", original("main/core/MCPServer"), ts.ScriptTarget.Latest, true)
const server = ast.statements.find(s => ts.isClassDeclaration(s) && s.name?.text === "MCPServer")
const methods = server.members.filter(m =>
  ts.isMethodDeclaration(m) && ["buildToolDefs", "enabledToolDefs", "enabledResourceDefs"].includes(m.name.text))
assert.equal(methods.length, 3)
const stub = [
  "class Catalog {", ...methods.map(m => m.getText(ast)), "}",
  "const view = new Catalog()",
  "view.buildToolDefs()",
  "exports.all = view.toolDefs",
  "exports.enabled = enabled => {",
  '  view.mcpConfig = { getConfig: key => key === "enabledTools" ? enabled : [] }',
  "  return { tools: view.enabledToolDefs(), resources: view.enabledResourceDefs() }",
  "}",
].join("\n")
const built = inspect("MCPServer.catalog.ts", stub, { ...metadata, getEnabledResourceDefs: policy.getEnabledResourceDefs })
const plain = x => JSON.parse(JSON.stringify(x))
const catalog = plain({
  ui: ui.MCP_ALL_TOOLS,
  defaults: ui.MCP_DEFAULT_ENABLED_TOOLS,
  risky: ui.MCP_RISKY_TOOLS,
  approval: ui.MCP_DEFAULT_APPROVAL,
  queryable: metadata.MCP_QUERYABLE_FLAGS,
  installable: metadata.MCP_INSTALLABLE_FLAGS,
  lifecycle: metadata.MCP_LIFECYCLE_FLAGS,
  database: metadata.MCP_DATABASE_FLAGS,
  tools: built.all.map(({ name, description, inputSchema }) => ({ name, description, inputSchema })),
  resources: built.enabled(ui.MCP_ALL_TOOLS).resources,
})
const names = entries => Array.from(entries, e => e.name)
const order = names(catalog.tools)
assert.deepEqual([...order].sort(), [...catalog.ui].sort())
assert.notDeepEqual(order, catalog.ui)
for (const [field, n] of Object.entries({ ui:18, defaults:16, risky:7, queryable:51, installable:49, lifecycle:34, database:7 })) {
  assert.equal(catalog[field].length, n)
  assert.equal(new Set(catalog[field]).size, n)
}
assert.deepEqual(names(built.all.filter(t => t.risky)), catalog.risky)
assert.deepEqual(catalog.approval, Object.fromEntries(catalog.risky.map(name => [name, "confirm"])))
assert.equal(catalog.resources.length, 2)
for (const enabled of [[], catalog.defaults, [...catalog.ui].reverse(), ...order.map(name => [name]), ["unknown"]]) {
  const result = built.enabled(enabled)
  assert.deepEqual(names(result.tools), order.filter(name => enabled.includes(name)))
  assert.deepEqual(plain(result.resources), catalog.resources.filter(r => enabled.includes(r.requiredTool)))
  for (const { uri, requiredTool } of catalog.resources) {
    assert.equal(policy.canReadResource(enabled, uri), enabled.includes(requiredTool))
  }
  assert.equal(policy.canReadResource(enabled, "flyenv://unknown"), false)
}
if (process.argv.includes("--write")) writeFileSync(target, JSON.stringify(catalog, null, 2) + "\n")
assert.deepEqual(JSON.parse(readFileSync(target, "utf8")), catalog)
console.log(rev, "18 protocol schemas, UI order, defaults, approvals, four flag lists and two resources matched")
