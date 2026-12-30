// Run with node --experimental-transform-types from the repository root.
import assert from "node:assert/strict"
import { registerHooks } from "node:module"

const first = { bin: "/opt/first/bin/consul", version: "1.20.0" }
const second = { bin: "/opt/second/bin/consul", version: "1.20.0" }
const report = { items: [first, second], issues: [], error: null }
const originalDirs = ["/opt/first", "/opt/second"]
const initial = () => ({ dirs: originalDirs, notes: {}, selected: "" })
let saved, writes, failures

globalThis.preferenceFixture = {
  signal(value) {
    return Object.assign(() => value, {
      set(next) { value = next },
      update(fn) { value = fn(value) },
    })
  },
  async request(route, args) {
    if (route.endsWith("Preferences.get")) return structuredClone(saved)
    assert.ok(route.endsWith("Preferences.saveChecked"))
    assert.deepEqual(args.expected, saved)
    saved = structuredClone(args.value)
    writes.push(saved)
    return structuredClone(saved)
  },
  fail(error) { failures.push(error) },
}
const stubs = new Map([
  ["nsh", "export const signal = globalThis.preferenceFixture.signal"],
  ["../../bridge", "export const request = globalThis.preferenceFixture.request"],
  ["../../core/Notification", "export const fail = globalThis.preferenceFixture.fail; export const notify = () => {}"],
  ["../../lang/index", "export const t = key => key"],
])
const hooks = registerHooks({
  resolve(specifier, context, next) {
    const stub = stubs.get(specifier)
    if (stub) return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(stub) }
    if (specifier.startsWith(".") && !specifier.endsWith(".ts")) return next(specifier + ".ts", context)
    return next(specifier, context)
  },
})
const { serviceInstallationTable } = await import("../../src/components/ServiceManager/Installations.ts")
hooks.deregister()

async function scan(name, changed, selected, expectedWrites) {
  saved = initial()
  writes = []
  failures = []
  const started = Promise.withResolvers()
  const scanned = Promise.withResolvers()
  const { list } = serviceInstallationTable(name, "Consul", {
    scanReport(dirs) {
      assert.deepEqual(dirs, originalDirs)
      started.resolve()
      return scanned.promise
    },
  }, () => true, { selectFirst: true })
  const completion = list.scan()
  await started.promise
  if (changed) saved = { ...saved, ...changed }
  scanned.resolve(report)
  assert.equal(await completion, true)
  assert.deepEqual(failures, [])
  assert.equal(list.selected(), selected)
  assert.equal(saved.selected, changed?.selected ?? selected)
  assert.equal(writes.length, expectedWrites)
}

await scan("firstChoice", undefined, first.bin, 1)
await scan("restoredChoice", { selected: second.bin }, second.bin, 0)
await scan("changedScope", { dirs: ["/opt/imported"] }, "", 0)
await scan("choiceOutsideOldScope", { selected: "/opt/imported/bin/consul" }, "", 0)
console.log("PASS default selection and three in-flight preference changes through the shared service table")

// The service table can see a child exit before the launcher finishes collecting stderr.
async function statusFeedback(windowMessage) {
  const command = Promise.withResolvers()
  const check = Promise.withResolvers()
  const notices = []
  const current = { generation: 4, pid: null, bin: first.bin, state: "stopped", error: null }
  const short = "OpenSearch exited (exit status: 1)"
  const detail = short + "\nwarning: temporary directory missing\nError: invalid argument"
  const failure = { ...current, state: "error", generation: 5, error: short }
  let observed = current
  let response = command.promise
  saved = { ...initial(), selected: first.bin }
  writes = []
  failures = []
  const { list, provider } = serviceInstallationTable("status" + Number(windowMessage), "OpenSearch", {
    async scanReport() { return report },
    async status() { return { ...observed } },
    control() { return response },
    check() { return check.promise },
  }, () => true, { selectFirst: true, bindRowStop: true,
    onError: windowMessage ? error => notices.push(error.message) : undefined })
  const display = () => provider.service.status()
  await list.scan()
  await list.refreshStatus()
  const starting = list.serviceAction("start")
  observed = failure
  await list.refreshStatus()
  assert.equal(list.service().error, short, "raw exit retained")
  assert.equal(display().error, windowMessage ? null : short, "interim notification")
  observed = { ...failure, error: detail }
  command.reject(new Error(detail))
  assert.equal(await starting, false)
  await list.refreshStatus()
  assert.equal(display().error, windowMessage ? null : detail)
  assert.deepEqual(notices, windowMessage ? [detail] : [])
  await list.refreshStatus()
  assert.equal(display().error, windowMessage ? null : detail)
  // A quick retry can fail before the next poll. The previous snapshot has
  // exactly the same message but it must not own the new notification.
  const retry = Promise.withResolvers()
  response = retry.promise
  const restarted = list.serviceAction("start")
  observed = { ...observed, generation: 6 }
  retry.reject(new Error(detail))
  assert.equal(await restarted, false)
  await list.refreshStatus()
  assert.equal(display().error, windowMessage ? null : detail)
  observed = { ...observed, generation: 7 }
  await list.refreshStatus()
  assert.equal(display().error, detail, "a later exit can have the same text")
  const checking = list.serviceAction("check")
  assert.equal(display().error, detail, "a configuration check does not change ownership")
  check.resolve({ output: "ok" })
  await checking
  await list.refreshStatus()
  observed = { ...current, state: "running", pid: 654, generation: 8, error: "file replaced" }
  await list.refreshStatus()
  assert.equal(display().bin, null, "keep the stop control when the executable is replaced")
  assert.equal(display().error, "file replaced")
  response = Promise.resolve(observed = { ...observed, error: null, generation: 9 })
  await list.serviceAction("restart")
  await list.refreshStatus()
  observed = { ...failure, error: detail, generation: 9 }
  await list.refreshStatus()
  assert.equal(display().error, detail, "unexpected exit after successful restart")
  if (windowMessage) assert.deepEqual(notices, [detail, detail])
}
await statusFeedback(true)
await statusFeedback(false)
console.log("PASS terminal service diagnostics, polling, independent exits and retained stop control")

// A scheduler failure is independent of scan or check errors, even for
// providers whose delayed restart does not lock the service controls.
async function restartFeedback(module, options) {
  const notices = []
  const status = { bin: first.bin, generation: 4, state: "running", pid: 1, error: null }
  const failed = { ...status, generation: 5, state: "error", pid: null, error: "restart failed" }
  let observed = status
  saved = { ...initial(), selected: first.bin }
  writes = []
  const pending = Promise.withResolvers()
  const started = Promise.withResolvers()
  const stale = Promise.withResolvers()
  let polling = false
  let calls = 0
  const { list, provider } = serviceInstallationTable(module, module, {
    async scanReport() { return report },
    async status() { return polling ? stale.promise : { ...observed } },
    async restartSaved(bin, generation) {
      assert.equal(bin, first.bin)
      assert.equal(generation, 4)
      if (++calls === 1 && options.retryRestart) throw Object.assign(Error(failed.error), { code: "start" })
      started.resolve()
      return pending.promise
    },
  }, () => true, { ...options, selectFirst: true, bindRowStop: true, onError: e => notices.push(e.message) })
  const display = () => provider.service.status().error
  await list.scan()
  await list.refreshStatus()
  const save = list.saveWithRestart(async () => ({ revision: "changed" }))
  await save("text", "original")
  await started.promise
  observed = failed
  await list.refreshStatus()
  assert.equal(display(), null, module + " pending restart")
  assert.equal(list.serviceBusy(), !!options.restartEachSave, "retain the original lock")
  polling = true
  const poll = list.refreshStatus()
  pending.reject(Object.assign(Error(failed.error), { code: "start" }))
  await new Promise(resolve => setImmediate(resolve))
  polling = false
  stale.resolve({ ...failed })
  await poll
  await new Promise(resolve => setImmediate(resolve))
  assert.equal(calls, options.retryRestart ? 2 : 1)
  assert.deepEqual(notices, [failed.error], module)
  assert.equal(display(), null, module + " late poll must not duplicate the restart notice")
  assert.equal(list.service().error, failed.error, module + " retain the underlying failure")
  observed = { ...failed, generation: 6 }
  await list.refreshStatus()
  assert.equal(display(), failed.error)
}

async function exactResponse() {
  const notices = []
  const failure = { generation: 5, pid: null, bin: first.bin, state: "error", error: "failed" }
  saved = { ...initial(), selected: first.bin }
  const { list, provider } = serviceInstallationTable("resolved", "OpenSearch", {
    async scanReport() { return report },
    async control() { return failure },
    async status() { return { ...failure, generation: 6 } },
  }, () => true, { onError: e => notices.push(e.message) })
  await list.scan()
  assert.equal(await list.serviceAction("start"), false)
  await list.refreshStatus()
  assert.deepEqual(notices, ["failed"])
  assert.equal(provider.service.status().error, "failed", "a resolved service already identifies its generation")
}

await Promise.all([
  restartFeedback("apache", {}),
  restartFeedback("caddy", { retryRestart: true }),
  restartFeedback("typesense", { restartEachSave: true }),
  exactResponse(),
])
console.log("PASS delayed configuration failures and explicit service generations")
