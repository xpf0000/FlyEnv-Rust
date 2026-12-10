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
  if (name === "../navigation") return next(name + ".ts", context)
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
