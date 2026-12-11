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
  nsh: "export const {signal, effect, cleanup, untracked} = globalThis.fixture",
  "../bridge": "export const request = async () => ({})",
  "../store/Preferences": "export const applySettings = () => {}",
  "../core/Notification": "export const fail = (error) => {throw error}",
}
registerHooks({ resolve(name, context, next) {
  if (Object.hasOwn(fixtures, name)) return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(fixtures[name]) }
  if (["../navigation", "./ModuleVisibility", "./ConfigRestarts"].includes(name)) return next(name + ".ts", context)
  return next(name, context)
} })
const { lazyService } = await import("../../src/core/Module/LazyService.ts")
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
