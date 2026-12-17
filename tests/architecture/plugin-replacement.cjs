// Run from the repository root with the adjacent FlyEnv dependencies installed.
// The market, registry and module collection are real. Bridge calls and the
// resource-owning NTP factory are isolated to count dispatches and disposals.
const { createRequire } = require("node:module")
const { resolve } = require("node:path")
const ts = createRequire(resolve("../FlyEnv/package.json"))("typescript")
const fs = require("node:fs"),
  assert = require("node:assert/strict")
const dependencies = new Map()
function load(path) {
  const p = resolve("src", path)
  const output = ts.transpileModule(fs.readFileSync(p, "utf8"), {
    fileName: p,
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.React },
  }).outputText
  const exports = {}
  Function(
    "exports",
    "require",
    output,
  )(exports, (id) => {
    if (!dependencies.has(id)) throw Error(id)
    return dependencies.get(id)
  })
  return exports
}
const deferred = () => {
  let resolve, reject
  const promise = new Promise((r, j) => {
    resolve = r
    reject = j
  })
  return { promise, resolve, reject }
}
const wait = () => new Promise((r) => setImmediate(r))
dependencies.set("nsh", {
  signal(v) {
    return Object.assign(() => v, { set: (x) => (v = x), update: (fn) => (v = fn(v)) })
  },
})
dependencies.set("../navigation", { groups: [], modules: [] })
dependencies.set("./ModuleVisibility", {})
const { AppModules } = load("core/AppModules.ts")
const base = {
  moduleType: "other",
  asideIndex: 72,
  isService: false,
  page: () => null,
  icon: "",
  label: { en: "", zh: "" },
}
const id = "ntp-server",
  setup = { ...base, typeFlag: "setup", moduleType: "settings" }
const modules = new AppModules("macOS", [setup])
let dirty = false,
  disposed = [],
  changes = 0,
  sequence = 0,
  response,
  active = true
const createNtpModule = () => {
  const generation = ++sequence
  return {
    ...base,
    typeFlag: id,
    generation,
    dirty: () => dirty,
    inUse: () => true,
    dispose() {
      disposed.push(generation)
    },
  }
}
dependencies.set("./Frp/Module", {})
dependencies.set("../../plugins/llama-cpp/render/Module", {})
dependencies.set("./OpenSearch/Module", { createOpenSearchModule: () => ({ ...base, typeFlag: "opensearch" }) })
dependencies.set("./Kafka/Module", { createKafkaModule: openJava => ({ ...base, typeFlag: "kafka", openJava }) })
dependencies.set("./NtpServer/Module", { createNtpModule })
for (const path of ["./AIMemory/render/Index", "../../plugins/command-shortcuts/render/manager", "../../plugins/command-shortcuts/render/Index"])
  dependencies.set(path, {})
const { beginPluginChange, registerPlugins } = load("plugins/Registry.tsx")
{
  const java = { ...base, typeFlag: "java" }
  const profile = new AppModules("macOS", [setup, java])
  profile.applyVisibility({ java: false })
  registerPlugins(profile, { items: [{ id: "kafka", module: "kafka", executable: true }] })
  assert(profile.select("kafka"))
  assert(!profile.select("java"))
  profile.get("kafka").openJava()
  assert.equal(profile.selected(), java)
  assert(!profile.isVisible("java"))
  assert(!profile.navigation().includes(java))
  assert(profile.select("kafka"))
  assert(!profile.select("java"))
}
const catalog = () => ({
  items: active ? [{ id, module: id, executable: true, enabledPreference: true, version: "0.1.7" }] : [],
})
dependencies.set("../../../bridge", {
  request: async (op, args) => {
    if (op === "plugins.catalog") return catalog()
    if (["plugins.market", "plugins.installed", "plugins.sources"].includes(op)) return []
    changes++
    return response.promise
  },
})
dependencies.set("../../../store/License", { hasActiveLicense: async () => true })
dependencies.set("../../../lang", { locale: () => "en" })
dependencies.set("./lang", { tr: (key) => key })
const market = load("modules/Setup/Plugins/controller.ts").createPluginMarket()
const item = { id, enabled: true, compatible: true, installed: "0.1.7", version: "0.1.7", official: true }
;(async () => {
  market.observeLocal(
    (snapshot) => registerPlugins(modules, snapshot),
    (key) => beginPluginChange(modules, key),
  )
  await wait()
  await market.refresh()
  const old = modules.get(id)
  assert(old)
  assert(!modules.remove(id))
  dirty = true
  for (const action of ["toggle", "install", "uninstall"]) await assert.rejects(market[action](item), /SaveDraft/)
  assert.equal(changes, 0)
  assert.equal(old, modules.get(id))
  dirty = false
  console.log("dirty editor blocked disable, reinstall and uninstall before host dispatch")
  response = deferred()
  const failed = market.toggle(item)
  assert(!modules.select(id))
  response.reject(Error("failed"))
  await assert.rejects(failed, /failed/)
  assert.equal(modules.get(id), old)
  assert(modules.select(id))
  modules.select("setup")
  console.log("failed mutation preserved original owner and released editor")
  response = deferred()
  const reinstall = market.install(item)
  assert(!modules.select(id))
  await market.refresh(true)
  assert.equal(modules.get(id), old)
  response.resolve(true)
  await reinstall
  const replacement = modules.get(id)
  assert.notEqual(replacement, old)
  assert.deepEqual(disposed, [1])
  assert(!modules.revoke(old))
  assert.equal(modules.get(id), replacement)
  await market.refresh()
  assert.equal(modules.get(id), replacement)
  console.log("same-version reinstall disposed old active owner once, stale revoke rejected")
  response = deferred()
  const enabledAgain = market.toggle({ ...item, enabled: false })
  response.resolve(true)
  await enabledAgain
  assert.equal(modules.get(id), replacement)
  assert.deepEqual(disposed, [1])
  response = deferred()
  const disable = market.toggle(item)
  active = false
  response.resolve(true)
  await disable
  assert(!modules.get(id))
  assert.deepEqual(disposed, [1, 2])
  console.log("disable revoked active owner")
  response = deferred()
  const enable = market.toggle({ ...item, enabled: false })
  active = true
  response.resolve(true)
  await enable
  assert.equal(modules.get(id).generation, 3)
  response = deferred()
  const uninstall = market.uninstall(item)
  active = false
  response.resolve(false)
  await uninstall
  assert(!modules.get(id))
  assert.deepEqual(disposed, [1, 2, 3])
  assert(market.restartRequired())
  assert.equal(beginPluginChange(modules, "setup"), undefined)
  assert.equal(modules.get("setup"), setup)
  console.log("re-enable created fresh instance; uninstall on committed false revoked owner; unrelated IDs unaffected")
  for (const status of ["running", "downloading", "saving", "dirty"]) {
    const row = modules.get(id)
    assert(!row)
    registerPlugins(modules, { items: [{ id, module: id, executable: true }] })
    const owner = modules.get(id)
    owner.dirty = () => status === "dirty"
    owner.inUse = () => status !== "dirty"
    assert(!modules.remove(id))
    registerPlugins(modules, { items: [] })
    assert(!modules.get(id))
    assert(disposed.includes(owner.generation))
  }
  console.log("committed revocation handles stale running, downloading, saving and dirty UI snapshots")

  const notices = []
  dependencies.set("../../../core/Module/DocumentController", load("core/Module/DocumentController.ts"))
  dependencies.set("../../../components/UI", { confirm: () => true })
  dependencies.set("../../../core/Notification", {
    notify: (...args) => notices.push(args),
    fail: error => notices.push(error),
  })
  dependencies.set("../config", load("plugins/NtpServer/config.ts"))
  const { createSettings } = load("plugins/NtpServer/render/settings.ts")
  const file = { text: "{}", path: "private", revision: "1" }
  for (const success of [true, false]) {
    let current = true
    const usage = deferred(), save = deferred()
    const settings = createSettings(
      { readConfig: key => key ? usage.promise : Promise.resolve(file) },
      () => save.promise,
      () => current,
    )
    await settings.prepareConfig()
    settings.document.replaceDraft('{"clock":{"mode":"real"}}')
    const pending = settings.load()
    const saving = settings.document.save()
    current = false
    usage.resolve(file)
    if (success) save.resolve({ ...file, revision: "2" })
    else save.reject(Error("stale error"))
    assert.equal(await pending, undefined)
    await saving
    assert.equal(await settings.prepareConfig(), undefined)
    assert.equal(await settings.load(), undefined)
    assert.deepEqual(notices, [])
  }
  console.log("disposed settings ignore late usage reads and suppress stale save success and failure notices")
})().catch((error) => {
  console.error(error)
  process.exit(1)
})
