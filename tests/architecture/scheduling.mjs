// Node 24+. Run against the actual controllers/Bootstrap, with deterministic
// reactive effects, injected bridge responses and a manually advanced interval.
import assert from "node:assert/strict"
import { registerHooks } from "node:module"

let observer
const cleanups = []
const clocks = new Map()
let nextClock = 0
globalThis.setInterval = (run) => { clocks.set(++nextClock, run); return nextClock }
globalThis.clearInterval = (id) => clocks.delete(id)
const clock = () => [...clocks.values()].forEach((run) => run())
const settle = () => new Promise((resolve) => setImmediate(resolve))
globalThis.fixture = {
  signal(value) {
    const subscribers = new Set()
    const read = () => {
      if (observer) { subscribers.add(observer); observer.sources.add(subscribers) }
      return value
    }
    read.set = (next) => {
      if (Object.is(next, value)) return
      value = next
      for (const notify of [...subscribers]) notify()
    }
    read.update = (update) => read.set(update(value))
    return read
  },
  effect(action) {
    let release
    const run = () => {
      release?.()
      for (const source of run.sources) source.delete(run)
      run.sources.clear()
      const parent = observer
      observer = run
      try { release = action() } finally { observer = parent }
    }
    run.sources = new Set()
    run()
    cleanups.push(() => { release?.(); for (const source of run.sources) source.delete(run) })
  },
  cleanup(action) { cleanups.push(action) },
  untracked(action) {
    const parent = observer
    observer = undefined
    try { return action() } finally { observer = parent }
  },
}
const fixtures = {
  nsh: "export const {signal, effect, cleanup, untracked} = globalThis.fixture; export const platform = { os: 'macos' }",
  "nsh/i18n": "export const setLocale = (value) => globalThis.fixture.locales.push(value)",
  "../lang/index": "export const locale = globalThis.fixture.signal('en')",
  "../theme/index": "export const accents = {blue:'#409eff'}; export const applyAppearance = (_, accent) => accent",
  "../bridge": "export const request = async (...args) => globalThis.fixture.request?.(...args) ?? {}",
  "../store/Preferences": "export const loadSettings = async () => {}",
  "../core/Notification": "export const fail = (error) => {throw error}",
}
registerHooks({ resolve(name, context, next) {
  if (Object.hasOwn(fixtures, name)) return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(fixtures[name]) }
  if (["../navigation", "./ModuleVisibility", "./ConfigRestarts",
    "../../core/Module/ModuleInstalledItem", "../../core/Module/VersionPreferences"].includes(name))
    return next(name + ".ts", context)
  return next(name, context)
} })
const { lazyService } = await import("../../src/core/Module/LazyService.ts")
{
  let toggles = 0
  const module = lazyService({ asideSwitch: true }, () => ({
    initialize: async () => true,
    service: { running: () => true, disabled: () => false, toggle: () => toggles++ },
  }))
  assert.equal(module.service.running(), false)
  module.service.toggle()
  await settle()
  assert.equal(module.service.running(), true)
  assert.equal(toggles, 0)
  module.service.toggle()
  await settle()
  assert.equal(toggles, 1)
}

const { AppModules } = await import("../../src/core/AppModules.ts")
const { bootstrap } = await import("../../src/app/Bootstrap.ts")
const { InstalledController } = await import("../../src/core/Module/ModuleInstalledItem.ts")
const { signal } = fixture
let constructed = 0, scans = 0, statusRequests = 0
const live = new Map()
const backend = new Set()
let unblock
const features = Array.from({length: 64}, (_, i) => lazyService({
  typeFlag: String(i), moduleType: "other", asideIndex: i, icon: "", label: {en: String(i), zh: String(i)}, isService: true, capabilities: ["service"],
}, (current) => {
  constructed++
  const running = signal(false)
  const status = () => { statusRequests++; running.set(backend.has(i)) }
  live.set(i, running)
  let first = true
  return {
    page: () => null,
    initialize: async () => {
      scans++
      if (i === 5 && first) { first = false; throw Error("factory unavailable") }
      if (i === 6) await new Promise((resolve) => { unblock = resolve })
      if (!current()) return false
      status()
      return true
    },
    service: {running, disabled: () => false, toggle() { backend.add(i); running.set(true) }},
    monitor: running, inUse: running, tick: status,
  }
}))
const registry = new AppModules("macOS", features)
assert.equal(constructed, 0)
bootstrap(registry, { activate() {}, dispose() {}, tick() {}, needsObservation: () => false })
await settle()
assert.deepEqual([constructed, scans, statusRequests, clocks.size], [1, 1, 1, 0])
clock()
console.log(JSON.stringify({ registered: 64, initialConstructed: constructed, initialScans: scans, initialStatus: statusRequests, idleClocks: clocks.size }))
features[1].service.toggle()
await settle()
assert.equal(clocks.size, 1)
assert.equal(live.get(1)(), true)
registry.select("2")
await settle()
const before = statusRequests
clock()
assert.equal(statusRequests - before, 1)
assert.equal(registry.remove("1"), false)
backend.delete(1)
clock()
assert.equal(live.get(1)(), false)
assert.equal(clocks.size, 0)
console.log(JSON.stringify({ visible: registry.activeId(), hiddenServiceRequestsPerTick: 1, clocksAfterExit: clocks.size }))
const flight = features[5].initialize()
assert.equal(flight, features[5].initialize())
await assert.rejects(flight)
assert.equal(await features[5].initialize(), true)
const delayed = features[6].initialize()
await settle()
registry.remove("6")
const atRemove = statusRequests
unblock()
assert.equal(await delayed, false)
assert.equal(statusRequests, atRemove)

let deliver
let calls = 0
const controller = new InstalledController({
  scan() { calls++; return new Promise((resolve) => { deliver = resolve }) },
  fail(error) { throw error },
})
const earlier = controller.scan()
assert.equal(controller.scan(), earlier)
const fresh = controller.refreshAfterChange()
assert.equal(fresh, controller.refreshAfterChange())
deliver([{bin: "old"}])
await earlier
await settle()
assert.equal(calls, 2)
const changedDuringFollowUp = controller.refreshAfterChange()
deliver([{bin: "intermediate"}])
await fresh
await settle()
assert.equal(calls, 3, "a change during the follow-up needs another real scan")
deliver([{bin: "new"}])
assert.equal(await changedDuringFollowUp, true)
assert.equal(controller.selected(), "new")
const removed = controller.scan()
controller.invalidate()
deliver([{bin: "obsolete"}])
assert.equal(await removed, false)
assert.deepEqual(controller.installations(), [])
for (const stop of cleanups) stop()
console.log("PASS concurrent activation, retry, stale disposal, coalesced refresh, hidden exit and idle teardown")

// A category is one persistence operation. Guard rejection and failed writes
// leave navigation usable and preserve an independently committed change.
const entries = ["a", "b", "c", "settings"].map(id => ({
  typeFlag: id, moduleType: id === "settings" ? "settings" : "site", label: { en: id, zh: id },
  icon: "", asideIndex: 0, isService: false,
}))
let allow = false
entries[1].canSetVisibility = () => allow
let rejectWrite = false
const saved = new Map([["unregistered", false]])
const snapshot = () => Array.from(saved, ([module, visible]) => ({module, visible}))
const writes = []
const storage = {
  read: async () => ({onboardingVersion:1,visibility:snapshot()}),
  async write(ids, visible) {
    writes.push(ids)
    if (rejectWrite) throw Error("read-only directory")
    for (const id of ids) saved.set(id, visible)
    return snapshot()
  },
}
const visibilityRegistry = new AppModules("macOS", entries, storage)
const visibility = visibilityRegistry.visibility
await visibility.load()
assert.equal(await visibility.set(entries.slice(0, 2), false), false)
assert.equal(writes.length, 0)
allow = true
const category = visibility.set(entries.slice(0, 2), false)
assert.equal(await visibility.set([entries[0]], true), false)
assert.equal(await category, true)
assert.deepEqual(writes, [["a", "b"]])
assert.equal(visibilityRegistry.activeId(), "c")
assert.equal(visibilityRegistry.select("b"), false)
rejectWrite = true
assert.equal(await visibility.set([entries[2]], false), false)
assert.equal(visibilityRegistry.isVisible("c"), true)
assert.match(visibility.error(), /read-only/)
rejectWrite = false
assert.equal(await visibility.set([entries[2]], false), true)
assert.equal(visibilityRegistry.activeId(), "settings")
assert.equal(await visibility.set([entries[3]], false), false)
assert.equal(saved.get("unregistered"), false)

let releaseGuard
entries[1].canSetVisibility = () => new Promise(resolve => { releaseGuard = resolve })
const waiting = visibility.set([entries[1]], true)
const removedWhileQueued = visibility.set([entries[0]], true)
await settle()
assert.equal(visibilityRegistry.remove("a"), true)
visibilityRegistry.register({ ...entries[0] })
releaseGuard(true)
assert.equal(await waiting, true)
assert.equal(await removedWhileQueued, false)
assert.equal(visibilityRegistry.isVisible("a"), false)
let releaseRead
storage.read = () => new Promise(resolve => { releaseRead = resolve })
const late = visibility.load()
await settle()
storage.read = async () => ({onboardingVersion:1,visibility:snapshot()})
await visibility.load()
await visibility.set([entries[2]], true)
releaseRead({onboardingVersion:1,visibility:[{module:"c",visible:false}]})
await late
assert.equal(visibilityRegistry.isVisible("c"), true)
console.log("PASS atomic visibility, guarded groups, active-page fallback, independent retry, removed targets and stale reads")

let acceptChoice, commitCount = 0
storage.read = async () => ({ onboardingVersion:0, visibility:[] })
storage.complete = () => {
  commitCount++
  return new Promise(resolve => { acceptChoice = resolve })
}
await visibility.load()
assert.equal(visibility.state(), "onboarding")
assert.equal(await visibility.set([entries[2]], false), false)
let prepared = 0
const completion = visibility.complete([{module:"c",visible:true}], () => prepared++)
await settle()
assert.equal(await visibility.complete(), false)
acceptChoice({committed:true,state:{onboardingVersion:1,visibility:[{module:"c",visible:true}]}})
assert.equal(await completion, true)
assert.deepEqual([visibility.state(),commitCount,prepared], ["ready",1,1])
await visibility.load()
storage.complete = async () => { throw Error("disk busy") }
assert.equal(await visibility.complete(), false)
assert.deepEqual([visibility.state(), visibility.saving(), visibility.error()], ["onboarding",false,"disk busy"])
storage.complete = async () => ({committed:false,state:{onboardingVersion:1,visibility:[{module:"b",visible:false}]}})
assert.equal(await visibility.complete(undefined, () => prepared++), true)
assert.equal(prepared, 1, "A late window must adopt the earlier decision and destination")
assert.equal(visibilityRegistry.isVisible("b"), false)
console.log("PASS first-run persistence acknowledgement, duplicate submission, failure retry and competing windows")

const { presetVisibility, presets } = await import("../../src/app/Onboarding/Presets.ts")
const { buildNavigation } = await import("../../src/core/AppModules.ts")
const registered = buildNavigation(["nginx", "redis", "node", "python", "mongodb", "startup-group", "php", "php-fpm", "hosts", "postgresql", "mysql", "mariadb", "apache", "memcached", "caddy"].map(typeFlag => ({
  typeFlag, moduleType:"other", asideIndex:0, icon:"", isService:true, label:{en:typeFlag,zh:typeFlag},
})))
const common = ["nginx", "mysql", "postgresql", "redis"]
const expected = {
  php:["php","php-fpm","apache","nginx","node","mysql","mariadb","redis"],
  node:["node","nginx","mysql","postgresql","mongodb","redis"],
  java:["java","gradle","tomcat",...common],
  python:["python",...common], go:["golang",...common], dotnet:["dotnet",...common],
  ruby:["ruby","node",...common], rust:["rust",...common],
}
assert.deepEqual(presets.map(preset => preset.id), Object.keys(expected))
for (const os of ["macOS", "Linux", "Windows"]) {
  const supported = new AppModules(os, registered).all()
  const foundation = ["startup-group","hosts","tools"]
  for (const selection of [[], ...Object.keys(expected).map(key => [key]), ["php","node","ruby"]]) {
    const wanted = new Set([...foundation, ...selection.flatMap(key => expected[key])])
    const patch = presetVisibility(supported, selection)
    assert.deepEqual(patch, supported.map(item => ({module:item.typeFlag,visible:wanted.has(item.typeFlag)})))
  }
  assert.deepEqual(presetVisibility(supported, "all"), supported.map(item => ({module:item.typeFlag,visible:true})))
}
let openGate
let starts = 0, activations = 0, inspections = 0
const beforeFirstUse = new AppModules("macOS", [{...entries[0], initialize() { starts++ }}], {
  read: async () => ({onboardingVersion:0,visibility:[]}),
  complete: () => new Promise(resolve => { openGate = resolve }),
})
bootstrap(beforeFirstUse, {
  activate() { activations++ }, dispose() {}, needsObservation() { inspections++; return false },
})
await settle()
const ack = beforeFirstUse.visibility.complete()
await settle()
assert.deepEqual([starts, activations, inspections], [0, 0, 0])
openGate({committed:true, state:{onboardingVersion:1, visibility:[]}})
await ack
await settle()
assert.deepEqual([starts, activations, inspections], [1, 1, 1])
console.log("PASS eight first-run presets, platform membership and post-acknowledgement activation")

const preferences = await import("../../src/store/Preferences.ts")
const { settings, saveSettings } = preferences
const callsToSettings = []
fixture.locales = []
fixture.request = (route, args) => new Promise((resolve, reject) => {
  callsToSettings.push({ route, args, resolve, reject })
})

const initial = { locale: "en", theme: "system", accent: "#409eff" }
const initialized = preferences.loadSettings(() => true)
await settle()
callsToSettings.shift().resolve(initial)
await initialized
fixture.locales = []
const failedLanguage = assert.rejects(saveSettings({ locale: "zh-CN" }), /locked/)
const dark = saveSettings({ theme: "dark" })
await settle()
assert.deepEqual(settings(), initial, "Pending appearance changes must not replace committed values")
assert.deepEqual(fixture.locales, [])
const rejected = callsToSettings.shift()
assert.deepEqual(rejected.args, { ...initial, locale: "zh-CN" })
rejected.reject(Error("settings locked"))
await failedLanguage
await settle()
const darkWrite = callsToSettings.shift()
assert.deepEqual(darkWrite.args, { ...initial, theme: "dark" })
darkWrite.resolve(darkWrite.args)
await dark
assert.deepEqual(settings(), darkWrite.args)

const chinese = saveSettings({ locale: "zh-CN" })
const tray = saveSettings({ trayStyle: "classic" })
await settle()
const chineseWrite = callsToSettings.shift()
assert.deepEqual(chineseWrite.args, { ...darkWrite.args, locale: "zh-CN" })
assert.deepEqual(settings(), darkWrite.args)
chineseWrite.resolve(chineseWrite.args)
await chinese
await settle()
const trayWrite = callsToSettings.shift()
assert.deepEqual(trayWrite.args, { ...chineseWrite.args, trayStyle: "classic" })
trayWrite.resolve(trayWrite.args)
await tray
assert.deepEqual(fixture.locales, ["en", "zh-CN", "zh-CN"])

let current = true
const loading = preferences.loadSettings(() => current)
const green = saveSettings({ accent: "#07855c" })
await settle()
assert.equal(callsToSettings.length, 1)
const priorRead = callsToSettings.shift()
assert.equal(priorRead.route, "settings.get")
current = false
priorRead.resolve(initial)
await loading
await settle()
const accentWrite = callsToSettings.shift()
assert.deepEqual(accentWrite.args, { ...trayWrite.args, accent: "#07855c" })
accentWrite.resolve(accentWrite.args)
await green
assert.deepEqual(settings(), accentWrite.args)
console.log("PASS appearance transactions merge only committed settings and release the queue after failure")

const recovering = await import("../../src/store/Preferences.ts?recover-load")
const readFailure = assert.rejects(recovering.loadSettings(() => true), /unreadable/)
const refusedEdit = assert.rejects(recovering.saveSettings({ accent: "#07855c" }), /unreadable/)
await settle()
callsToSettings.shift().reject(Error("settings unreadable"))
await readFailure
await settle()
const failedRead = callsToSettings.shift()
assert.equal(failedRead.route, "settings.get", "A failed startup read must not permit a blind settings write")
failedRead.reject(Error("settings unreadable"))
await refusedEdit
assert.deepEqual(recovering.settings(), initial)

const restored = { locale: "zh-CN", theme: "dark", accent: "#aa6520", trayStyle: "classic" }
const recoveredEdit = recovering.saveSettings({ accent: "#07855c" })
await settle()
const recoveryRead = callsToSettings.shift()
assert.equal(recoveryRead.route, "settings.get")
recoveryRead.resolve(restored)
await settle()
const recoveryWrite = callsToSettings.shift()
assert.deepEqual(recoveryWrite.args, { ...restored, accent: "#07855c" })
recoveryWrite.resolve(recoveryWrite.args)
await recoveredEdit
assert.deepEqual(recovering.settings(), recoveryWrite.args)
console.log("PASS failed startup settings read blocks blind writes and recovers the disk baseline")

const themeWrite = saveSettings({ editorConfig: { theme: "hc-black" } })
const badSize = assert.rejects(saveSettings({ editorConfig: { fontSize: 25 } }), /locked/)
const lineWrite = saveSettings({ editorConfig: { lineHeight: 1.75 } })
await settle()
const themeRequest = callsToSettings.shift()
assert.deepEqual(themeRequest.args.editorConfig, {theme:"hc-black", fontSize:16, lineHeight:2})
themeRequest.resolve(themeRequest.args)
await themeWrite
await settle()
const sizeRequest = callsToSettings.shift()
assert.deepEqual(sizeRequest.args.editorConfig, {theme:"hc-black", fontSize:25, lineHeight:2})
sizeRequest.reject(Error("locked"))
await badSize
await settle()
const lineRequest = callsToSettings.shift()
assert.deepEqual(lineRequest.args.editorConfig, {theme:"hc-black", fontSize:16, lineHeight:1.75})
lineRequest.resolve(lineRequest.args)
await lineWrite
assert.deepEqual(settings().editorConfig, lineRequest.args.editorConfig)
console.log("PASS editor changes merge field by field and ignore rejected saves")

const { editorMetrics } = await import("../../src/theme/EditorMetrics.ts")
for (const [fontSize, lineHeight, size, height] of [
  [16, 2, 16, 32], [18, 1.5, 18, 27], [0, 0, 12, 18], [14, 7.99, 14, 112],
  [14, 8, 14, 8], [3, 0.1, 6, 8], [114, 180, 100, 150], [15, -1, 15, 23],
]) assert.deepEqual(editorMetrics({fontSize, lineHeight}), {fontSize:size, lineHeight:height})
console.log("PASS macOS Monaco defaults, fractions, clamps and multiplier boundary")

// Exercise the normal installation table and ordered preference queue. The
// bridge fixture outlives the table so a fresh owner must recover the choice.
fixtures["../../bridge"] = fixtures["../bridge"]
fixtures["../../lang/index"] = 'export const t = key => key'
fixtures["../../core/Notification"] = 'export const fail = error => globalThis.fixture.errors.push(error.message); export const notify = () => {}'
const { serviceInstallationTable } = await import("../../src/components/ServiceManager/Installations.ts")
async function deletionCase(selected, survivors, expected, scenario) {
  const deleted = "/managed/etcd"
  const notes = { [deleted]: "remove", "/a": "A", "/b": "B" }
  let disk = { selected, dirs: ["/custom"], notes }
  fixture.errors = []
  let resumeChoice, rejectChoice = scenario === "write failure"
  fixture.request = async (route, values) => {
    if (route === "etcdPreferences.save") {
      if (values.selected === "/b" && scenario === "new choice")
        await new Promise(resolve => { resumeChoice = resolve })
      if (values.selected === "/a" && rejectChoice) {
        rejectChoice = false
        throw Error("write failure")
      }
      disk = structuredClone(values)
    } else assert.equal(route, "etcdPreferences.get")
    return structuredClone(disk)
  }
  const rows = bins => ({items: bins.map(bin => ({bin, version: "3.7.4"})), issues: [], error: null})
  const client = { scanReport: async () => rows([deleted, ...survivors]) }
  const open = () => serviceInstallationTable("etcd", "Etcd", client, () => true)
  const { list, provider, forgetRemoved } = open()
  assert(await list.scan())
  assert.equal(list.selected(), selected)
  let complete
  client.scanReport = () => new Promise(resolve => { complete = resolve })
  const prior = list.scan()
  await settle()
  await forgetRemoved(deleted)
  if (scenario === "new choice") provider.selectVersion("/b")
  const refresh = list.refreshAfterChange()
  const fresh = rows(survivors)
  if (scenario === "scan failure") fresh.error = Error("scan failure")
  client.scanReport = async () => fresh
  complete(rows([deleted, ...survivors]))
  await prior
  if (scenario === "new choice") {
    await settle()
    resumeChoice()
  }
  assert.equal(await refresh, scenario !== "scan failure")
  if (scenario === "scan failure" || scenario === "write failure") {
    assert.equal(fixture.errors.shift(), scenario)
    assert.equal(disk.selected, "")
    assert.equal(list.selected(), "")
    if (scenario === "write failure") assert.equal(list.installations().length, survivors.length)
    fresh.error = null
    assert(await list.scan())
  }
  assert.equal(list.selected(), expected)
  assert.deepEqual(disk, {selected: expected, dirs: ["/custom"], notes: {"/a": "A", "/b": "B"}})
  const reopened = open()
  assert(await reopened.list.scan(false))
  assert.equal(reopened.list.selected(), expected)
  assert.equal(reopened.provider.notes.get("/b"), "B")
  assert.equal(reopened.provider.notes.get(deleted), "")
  assert.deepEqual(fixture.errors, [])
}
await deletionCase("/managed/etcd", ["/a", "/b"], "/a")
await deletionCase("/b", ["/a", "/b"], "/b")
await deletionCase("/managed/etcd", [], "")
await deletionCase("/managed/etcd", ["/a", "/b"], "/b", "new choice")
await deletionCase("/managed/etcd", ["/a"], "/a", "scan failure")
await deletionCase("/managed/etcd", ["/a"], "/a", "write failure")
console.log("PASS deletion reselects the first surviving installation after a fresh scan and preserves other notes across reopen")
