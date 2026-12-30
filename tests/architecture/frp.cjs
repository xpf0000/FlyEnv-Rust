// node --test tests/architecture/frp.cjs. The only file/network/OS effects here
// are reading TS sources. Exercise the real stores with a deterministic clock.
const assert = require("node:assert/strict")
const { beforeEach, test } = require("node:test")
const { readFileSync } = require("node:fs")
const { resolve } = require("node:path")
const { createRequire } = require("node:module")
const ts = createRequire(resolve("../FlyEnv/package.json"))("typescript")
const tick = () => new Promise(resolve => setImmediate(resolve))
const deferred = () => {
  let resolve
  const task = new Promise(done => { resolve = done })
  return { task, resolve }
}
const events = [], timers = new Map()
function signal(value) {
  return Object.assign(() => value, { set: x => { value = x }, update: f => { value = f(value) } })
}
const modules = {
  nsh: { signal },
  "../../core/Notification": {
    notify: key => events.push(key),
    fail: error => events.push(error.message),
  },
  "./common": { commonMessages: {} },
}
function load(path) {
  const js = ts.transpileModule(readFileSync("src/" + path + ".ts", "utf8"), {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  }).outputText
  const exports = {}
  Function("exports", "require", "setTimeout", "clearTimeout", js)(exports, key => {
    assert.ok(key in modules, key)
    return modules[key]
  }, (fn, delay) => { timers.set(fn, delay); return fn }, fn => timers.delete(fn))
  return exports
}
const lang = modules["../../lang"] = load("lang/index")
const { tr } = modules["./lang"] = load("plugins/Frp/lang")
const { createProfiles, createDashboard, profileRemoval } = load("plugins/Frp/Controller")
const { formFor, payload, types, label } = load("plugins/Frp/Form")
modules["./ConfigRestarts"] = load("core/Module/ConfigRestarts")
const { InstalledController } = load("core/Module/ModuleInstalledItem")
beforeEach(() => {
  events.length = 0
  timers.clear()
  lang.locale.set("en")
})
const rows = [{ name: "frpc.toml", active: true }, { name: "office.toml", active: false }]
const proxies = { profile: "frpc.toml", rows: [{ name: "ssh" }] }
function model(ops = {}, runtime = {}, current = () => true, picker = async () => null) {
  return createProfiles({
    async restartSaved(bin, generation) {
      events.push(["restartSaved", bin, generation])
      if (ops.restartSaved) return ops.restartSaved(bin, generation)
      return { state: "running", bin, generation: generation + 1 }
    },
    async specific(name, args) {
      events.push(name)
      if (ops[name]) return ops[name](args)
      return name === "listConfigs" ? rows : name === "getProxies" ? proxies : true
    },
  }, current, {
    serviceBusy: () => false, service: () => ({ state: "running", bin: "/owned/frpc", generation: 8 }),
    refreshStatus: async () => { events.push("status"); return true },
    ...runtime,
  }, picker)
}

test("both reads coalesce, writes wait for both, refresh one list and release on failure", async () => {
  const first = deferred(), second = deferred()
  let reads = 0
  const m = model({
    listConfigs: () => ++reads === 1 ? first.task : rows,
    getProxies: () => second.task,
    createConfig: () => { throw Error("duplicate") },
  })
  assert.equal(m.load("configs"), m.load("configs"))
  assert.equal(m.load("proxies"), m.load("proxies"))
  const save = m.create("office", "")
  assert.equal(await m.activate("office.toml"), false)
  first.resolve(rows)
  await tick()
  assert.deepEqual(events, ["listConfigs", "getProxies"])
  second.resolve(proxies)
  assert.equal(await save, false)
  assert.deepEqual(events.slice(2), ["createConfig", "duplicate", "listConfigs"])
  assert.equal(m.busy(), false)
  assert.equal(await m.note("office.toml", "changed"), true)
  assert.deepEqual(events.slice(5), ["setConfigNote", "listConfigs"])
})

test("specified profile never falls back; startup remains independent, including errors", async () => {
  const m = model()
  assert.equal(await m.target("office.toml"), "office.toml")
  assert.equal(await m.target(""), "frpc.toml")
  await assert.rejects(m.target("missing.toml"), /not found/)
  await assert.rejects(model({ listConfigs: () => { throw Error("broken state") } }).target(""), /broken state/)
  await m.create("staging", "")
  assert.deepEqual(events.slice(-3), ["createConfig", "frp.profileCreated", "listConfigs"])
})

test("only a committed change affecting the running instance restarts, with independent failures", async () => {
  await model().activate("office.toml")
  assert.deepEqual(events, ["setActiveConfig", "frp.startupChanged", ["restartSaved", "/owned/frpc", 8], "status", "listConfigs"])
  await model({ deleteConfig: () => false }).removeConfig("office.toml")
  assert.deepEqual(events.slice(-3), ["deleteConfig", "frp.profileDeleted", "listConfigs"])
  await model({}, { serviceBusy: () => true }).removeProxy("frpc.toml", "ssh")
  assert.deepEqual(events.slice(-4), ["removeProxy", "frp.proxyDeleted", "frp.pendingRestart", "getProxies"])
  const m = model({ restartSaved: () => { throw Error("restart refused") } })
  assert.equal(await m.saveProxy("frpc.toml", "", payload(formFor())), true)
  assert.deepEqual(events.slice(-6), [
    "addProxy", "frp.proxySaved", ["restartSaved", "/owned/frpc", 8], "status", "frp.applyFailed", "getProxies",
  ])
  assert.deepEqual(m.proxies(), proxies.rows)
})

test("the write captures profile and original name, failed refresh clears proxy identity", async () => {
  let args, reads = 0
  lang.locale.set("zh-CN")
  const m = model({
    updateProxy: value => { args = value; return false },
    getProxies: () => { if (++reads === 2) throw Error("bad TOML"); return proxies },
  })
  await m.load("proxies")
  const proxy = payload({ ...formFor(), name: "new" })
  await m.saveProxy(m.profile(), "ssh", proxy)
  assert.deepEqual(args, { zh: true, profile: "frpc.toml", name: "ssh", proxy })
  assert.equal(m.profile(), "")
  assert.deepEqual(m.proxies(), [])
  assert.equal(m.busy(), false)
  assert.equal(tr("deleteProxy", { name: "ssh" }), "确定删除代理「ssh」？")
})

test("all five proxy types omit hidden input; edit restores HTTPS paths and multi-line domains", () => {
  assert.deepEqual(types, ["tcp", "udp", "http", "https", "tcpmux"])
  assert.match(label("tcpmux"), /TCPMUX/)
  const form = { ...formFor(), name: " docs ", crtPath: "/crt", keyPath: "/key", domains: " a \r\n\nb " }
  for (const type of types) {
    const proxy = payload({ ...form, type })
    const tcp = type === "tcp" || type === "udp"
    assert.equal(proxy.name, "docs")
    assert.equal(proxy.localIP, "127.0.0.1")
    assert.equal(proxy.localPort, 8080)
    assert.equal(proxy.remotePort, tcp ? 6080 : 0)
    assert.deepEqual(proxy.customDomains, tcp ? [] : ["a", "b"])
    assert.equal(proxy.multiplexer, type === "tcpmux" ? "httpconnect" : "")
    assert.equal(proxy.crtPath, type === "https" ? "/crt" : "")
    assert.equal(proxy.keyPath, type === "https" ? "/key" : "")
    if (type === "https") assert.deepEqual(formFor(proxy), { ...form, type, domains: "a\nb", name: "docs" })
  }
})

test("timeout performs one readback, ignores late success and does not repeat the write", async () => {
  const write = deferred()
  const m = model({ createConfig: () => write.task })
  const pending = m.create("test", "")
  await tick()
  const [[timer, delay]] = timers
  assert.equal(delay, 30000)
  timer()
  await pending
  write.resolve(true)
  await tick()
  assert.deepEqual(events, ["createConfig", tr("timeoutRefresh"), "listConfigs"])
  assert.equal(timers.size, 0)
})

test("picker cancellation, single flight and late result after deactivation", async () => {
  assert.equal(await model().pick("crt", ""), null)
  const choice = deferred()
  let active = true, calls = 0
  const m = model({}, {}, () => active, () => { calls++; return choice.task })
  const result = m.pick("key", "")
  await m.pick("crt", "")
  assert.equal(calls, 1)
  assert.deepEqual([...timers.values()], [300000])
  active = false
  choice.resolve("/tmp/example.key")
  assert.equal(await result, undefined)
  assert.equal(m.busy(), false)
})

test("dashboard single flight, generation change, disabled and failed open", async () => {
  let target = "1"
  const read = deferred()
  const url = "http://127.0.0.1:7500"
  const dashboard = createDashboard(() => { events.push("read"); return read.task },
    async url => { events.push(url); return { opened: false } }, () => target)
  const opened = dashboard.show()
  await dashboard.show()
  target = "2"
  read.resolve(url)
  await opened
  assert.deepEqual(events, ["read"])
  await dashboard.show()
  assert.deepEqual(events.slice(-3), ["read", url, tr("operationFailed")])
  assert.equal(dashboard.opening(), false)
  await createDashboard(async () => "", assert.fail, () => target).show()
  assert.equal(events.at(-1), "frp.disabled")
})

test("host save binds the backup revision and restarts the selected running generation after 800ms", async () => {
  const bin = "/owned/frpc", state = { state: "running", bin, generation: 8 }
  const list = new InstalledController({
    fail: assert.fail,
    restartSaved: async (...args) => { events.push(args); return { ...state, generation: 9 } },
  })
  list.installations.set([{ bin }])
  list.selected.set(bin)
  list.service.set(state)
  const save = list.saveWithRestart(async (text, revision) => {
    events.push([text, revision])
    return { path: "office.toml", revision: "next" }
  })
  await save("updated", "office:original")
  assert.deepEqual(events, [["updated", "office:original"]])
  const [[timer, delay]] = timers
  assert.equal(delay, 800)
  timer()
  await tick()
  assert.deepEqual(events[1], [bin, 8])
  assert.equal(list.service().generation, 9)
})

test("leaving the service tab before the dashboard resolves prevents external navigation", async () => {
  let visible = true, opened = false
  const dashboard = createDashboard(async () => "http://127.0.0.1:7500",
    async () => { opened = true; return { opened: true } }, () => "running")
  const pending = dashboard.show(() => visible)
  visible = false
  await pending
  assert.equal(opened, false)
  assert.equal(dashboard.opening(), false)
  await dashboard.show()
  assert.equal(opened, true)
})

test("deactivation releases both flights without publishing results or a queued write", async () => {
  const read = deferred()
  let live = true
  const m = model({ getProxies: () => read.task }, {}, () => live)
  const loaded = m.load("proxies")
  const queued = m.activate("office.toml")
  await tick()
  live = false
  read.resolve(proxies)
  await loaded
  assert.equal(await queued, false)
  assert.deepEqual(events, ["getProxies"])
  assert.equal(m.profile(), "")
  assert.equal(m.busy(), false)
})

test("deleting a profile respects in-flight saves, declined confirmation, draft changes and failed deletes", async () => {
  const { DocumentController } = load("core/Module/DocumentController")
  const write = deferred()
  const file = { path: "office.toml", text: "first", revision: "original" }
  const document = new DocumentController({
    read: async () => file, save: () => write.task, saved: () => {}, fail: assert.fail,
  })
  await document.load()
  document.draft.set("edited")
  const sessions = new Map([[file.path, document], ["frpc.toml", {}]])
  let accepted = false, captured, deletion = false, onConfirm
  const removal = profileRemoval(name => sessions.get(name), name => sessions.delete(name), async (_, question) => {
    captured = question
    onConfirm?.()
    return accepted
  })
  const m = model({
    deleteConfig() {
      if (!deletion) throw Error("unlink failed")
      return false // deleting a non-startup profile does not require a restart
    },
    listConfigs: () => deletion ? [rows[0]] : rows,
  })
  await m.load("configs")
  const remove = () => removal.remove(m, file.path, () => true)
  const saving = document.save()
  await remove()
  assert.equal(captured, undefined)
  write.resolve({ ...file, text: "edited", revision: "new" })
  await saving
  document.draft.set("not saved")
  await remove()
  assert.equal(captured, "Delete the profile “office.toml” and discard its unsaved changes?")
  accepted = true
  onConfirm = () => document.draft.set("newer draft")
  await remove()
  assert.deepEqual(events, ["listConfigs"])
  onConfirm = undefined
  await remove()
  assert.ok(events.includes("unlink failed"))
  assert.equal(sessions.get(file.path).draft(), "newer draft")
  deletion = true
  await remove()
  assert.deepEqual([...sessions.keys()], ["frpc.toml"])
})

test("a stop or same-bin replacement while writing cannot redirect a committed restart", async () => {
  for (const next of ["stopped", "running"]) {
    const write = deferred()
    const state = { state: "running", bin: "/owned/frpc", generation: 8 }
    const m = model({ setActiveConfig: () => write.task }, { service: () => state })
    const pending = m.activate("office.toml")
    await tick()
    state.state = next
    state.generation++
    write.resolve(true)
    assert.equal(await pending, true)
    assert.deepEqual(events, ["setActiveConfig", "frp.startupChanged", "listConfigs"])
    events.length = 0
  }
})

test("a stale running snapshot sends only its saved generation and reconciles a superseded restart", async () => {
  let status = { state: "running", bin: "/owned/frpc", generation: 8 }
  const m = model({
    restartSaved: () => { throw Object.assign(Error("already stopped"), { code: "superseded" }) },
  }, {
    service: () => status,
    refreshStatus: async () => {
      status = { state: "stopped", generation: 9, bin: null }
      events.push("status")
      return true
    },
  })
  assert.equal(await m.removeProxy("frpc.toml", "ssh"), true)
  assert.deepEqual(events, ["removeProxy", "frp.proxyDeleted", ["restartSaved", "/owned/frpc", 8], "status", "getProxies"])
  assert.equal(status.state, "stopped")
  assert.equal(m.busy(), false)
})

test("a status refresh error does not turn a committed proxy write into a failed submit", async () => {
  const m = model({}, { refreshStatus: async () => { throw Error("status unavailable") } })
  assert.equal(await m.removeProxy("frpc.toml", "ssh"), true)
  assert.deepEqual(events, ["removeProxy", "frp.proxyDeleted", ["restartSaved", "/owned/frpc", 8],
    "status unavailable", "getProxies"])
  assert.equal(m.busy(), false)
})

test("profile, proxy and certificate errors stay inside the active native sheet", async () => {
  const failure = () => { throw Error("invalid input") }
  const m = model({ createConfig: failure, addProxy: failure, updateProxy: failure }, {}, () => true, failure)
  const errors = []
  const report = error => errors.push(error.message)
  assert.equal(await m.create("taken", "", report), false)
  assert.equal(await m.saveProxy("frpc.toml", "", payload(formFor()), report), false)
  assert.equal(await m.saveProxy("frpc.toml", "ssh", payload(formFor()), report), false)
  assert.equal(await m.pick("key", "", report), undefined)
  assert.deepEqual(errors, Array(4).fill("invalid input"))
  assert.deepEqual(events, ["createConfig", "listConfigs", "addProxy", "getProxies", "updateProxy", "getProxies"])
})

test("only manual FRP refresh bypasses the ordinary release cache and joins concurrent clicks", async () => {
  const library = modules["../../core/Module/ModuleStaticItem"] = load("core/Module/ModuleStaticItem")
  const operations = { catalog: async () => { events.push("cache"); return [{ version: "0.61.0" }] } }
  modules["./ManagedArchiveSource"] = {
    managedArchiveSource: () => ({ operations, source: new library.StaticController(operations) }),
  }
  modules["../components/VersionManager/ParallelArchiveSource"] = load("components/VersionManager/ParallelArchiveSource")
  const { parallelArchiveSource } = load("plugins/ParallelArchiveSource")
  const { source } = parallelArchiveSource({}, {}, {
    name: version => version,
    refreshCatalog: async () => { events.push("manual"); return [{ version: "0.72.1" }] },
  })
  source.enter()
  await tick()
  assert.equal(source.catalog()[0].version, "0.61.0")
  await Promise.all([source.refresh(), source.refresh()])
  assert.equal(source.catalog()[0].version, "0.72.1")
  assert.deepEqual(events, ["cache", "manual"])
  source.dispose()
})
