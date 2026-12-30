import assert from "node:assert/strict"
import { registerHooks } from "node:module"

// Exercise the production controller without waiting on a real Flutter SDK lock.
const modules = {
  nsh: 'export const computed = f => f, signal = x => Object.assign(() => x, {set: y => x = y, update: f => x = f(x)})',
  "../../core/Notification": 'export const fail = () => {}, notify = () => {}',
}
registerHooks({ resolve(specifier, context, next) {
  if (Object.hasOwn(modules, specifier))
    return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(modules[specifier]) }
  return next(specifier === "./Doctor" ? "./Doctor.ts" : specifier, context)
} })
const { generalState } = await import("../../src/modules/Flutter/GeneralState.ts")
const pending = Promise.withResolvers()
const calls = []
let ok = false
const state = generalState({
  async specific(op) {
    calls.push(op)
    if (op === "sdkInfo") return calls.length === 1 ? pending.promise : { flutterVersion: "new" }
    if (op === "advancedAction") return { ok, output: "", message: "command" }
    if (op === "androidDevices") return { summary: { online: 1 } }
    if (op === "doctor") return { items: ["ready"] }
    return {}
  },
}, () => true, () => { throw new Error("unexpected installation refresh") })
state.mount()
await new Promise(resolve => setImmediate(resolve))
assert.deepEqual(calls, ["sdkInfo", "doctor", "androidReadiness", "androidDevices"])
assert.deepEqual(state.doctor(), ["ready"])
assert.equal(state.sdkLoading(), true)
await state.run("upgrade", "")
assert.deepEqual(calls.slice(4), ["advancedAction"])
ok = true
await state.run("channel-switch", "stable")
await state.run("clean", "/project")
pending.resolve({ flutterVersion: "stale" })
await new Promise(resolve => setImmediate(resolve))
assert.equal(state.sdk().flutterVersion, "new")
assert.deepEqual(calls.slice(5), ["advancedAction", "sdkInfo", "advancedAction"])
state.dispose()
await state.run("upgrade", "")
assert.equal(calls.length, 8)
console.log("PASS independent Flutter startup, success-only SDK refresh and late results")
