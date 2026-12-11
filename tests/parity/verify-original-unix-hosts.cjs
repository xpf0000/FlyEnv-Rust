// Run pinned queue/edit logic against a memory-only helper, without loading its real transport.
const assert = require("node:assert/strict")
const { execFileSync } = require("node:child_process")
const { createRequire } = require("node:module")
const path = require("node:path")
const vm = require("node:vm")

const original = path.resolve(process.argv[2] || path.join(__dirname, "../../../FlyEnv"))
const pin = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
const ts = createRequire(path.join(original, "package.json"))("typescript")

function load(file, imports) {
  const source = execFileSync("git", ["-C", original, "show", pin + ":" + file], {encoding: "utf8"})
  const js = ts.transpileModule(source, {compilerOptions: {
    module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, esModuleInterop: true,
  }}).outputText
  const module = {exports: {}}
  vm.runInNewContext(js, {module, exports: module.exports, require(name) {
    assert.ok(Object.hasOwn(imports, name), name)
    return imports[name]
  }}, {filename: file})
  return module.exports
}

function deferred() {
  let finish
  const promise = new Promise(resolve => { finish = resolve })
  return {promise, finish}
}

async function queue(macOS) {
  const calls = [], errors = [], entry = deferred(), gate = deferred()
  let changed = true
  const syncNames = []
  const tool = {async send(module, method, value) {
    assert.equal(module, "host")
    calls.push(method)
    if (method === "readHosts") return {content: "# local", digest: "current-snapshot"}
    if (method === "replaceHostsContent") {
      assert.equal(value.digest, "from-editor")
      entry.finish()
      await gate.promise
      throw Error("fixture cancelled")
    }
    if (method === "dnsRefresh") throw Error("fixture resolver unavailable")
    assert.equal(value.digest, "current-snapshot")
    syncNames.push(...value.entries.map(row => row.domain))
    return changed
  }}
  const host = load("src/fork/module/Host/UnixHosts.ts", {
    "@shared/utils": {isMacOS: () => macOS, appDebugLog: async (label) => errors.push(label)},
    "../../Helper": tool, "node:path": path,
  })
  await assert.rejects(host.replaceUnixHosts("draft", ""), /digest/)
  const edit = host.replaceUnixHosts("draft", "from-editor")
  await entry.promise
  const sync = host.syncUnixHosts(["127.0.0.1 test.invalid"])
  const drain = host.finishUnixHostsEditing()
  await assert.rejects(host.replaceUnixHosts("late", "from-editor"), /closing/)
  await assert.rejects(host.syncUnixHosts(["127.0.0.1 late.invalid"]), /closing/)
  assert.deepEqual(calls, ["replaceHostsContent"])
  gate.finish()
  await assert.rejects(edit, /cancelled/)
  assert.equal(await sync, true)
  await drain
  changed = false
  assert.equal(await host.syncUnixHosts([]), false)
  assert.deepEqual(syncNames, ["test.invalid"])
  assert.deepEqual(calls, ["replaceHostsContent", "readHosts", "syncManagedEntries",
    ...(macOS ? ["dnsRefresh"] : []), "readHosts", "clearManagedEntries"])
  assert.equal(errors.length, macOS ? 1 : 0)
  console.log(macOS ? "macOS branch" : "Linux branch", calls.join(" -> "))
}

async function renderer() {
  const settings = {write: false, ipv6: true}, errors = [], warnings = [], off = []
  let respond, saves = 0
  const imports = {
    "@/util/IPC": {send: () => ({then: handler => { respond = handler }}), off: key => off.push(key)},
    "@/store/app": {AppStore: () => ({config: {setup: {hosts: settings}}, saveConfig: async () => {
      saves++
      throw Error("fixture preference save failed")
    }})},
    "@/util/Index": {reactiveBind: object => object},
    "@/util/Element": {MessageError: s => errors.push(s), MessageWarning: s => warnings.push(s), MessageSuccess() {}},
    "@lang/index": {I18nT: key => key},
  }
  const controller = load("src/render/components/Host/HostsSettingsController.ts", imports).default
  const first = controller.setWrite(true)
  assert.equal(await controller.setIPv6(false), false)
  respond("first", {code: 200})
  assert.equal(controller.saving, true)
  assert.equal(settings.write, false)
  respond("first", {code: 1, msg: "fixture cancelled"})
  assert.equal(await first, false)
  assert.equal(saves, 0)
  assert.equal(settings.write, false)
  const second = controller.setWrite(true)
  respond("second", {code: 0, data: true})
  await second
  assert.equal(settings.write, true)
  assert.equal(saves, 1)
  assert.equal(errors.length, 1)
  assert.equal(warnings.length, 1)
  assert.deepEqual(off, ["first", "second"])
  const editor = load("src/render/components/Host/UnixHosts.ts", imports)
  const result = (disk, draft) => editor.reconcileUnixHostsSave({content: disk, digest: "new"}, "sent", draft, "old")
  assert.equal(result("sent", "typed while saving").digest, "new")
  assert.equal(result("external", "typed while saving").digest, "old")
  assert.equal(result("external", "typed while saving").content, "typed while saving")
  console.log("renderer: cancellation, progress, preference-save failure and concurrent draft reconciled")
}
async function main() {
  await queue(true)
  await queue(false)
  await renderer()
}
main().catch(error => { console.error(error); process.exitCode = 1 })
