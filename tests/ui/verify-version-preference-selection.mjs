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
