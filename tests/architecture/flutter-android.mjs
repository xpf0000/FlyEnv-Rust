import assert from "node:assert/strict"
import { registerHooks } from "node:module"

// Drive the production probe and the shared doctor request with a manual clock.
const modules = {
  nsh: 'export const computed=f=>f, signal=x=>Object.assign(()=>x,{set:y=>x=y,update:f=>x=f(x)}), Clipboard={writeText:text=>globalThis.copies.push(text)}, openUrl=()=>{}',
  "nsh/base": "export const AlertDialog = {}",
  "flyenv-native": "export const FlyEnv = {}",
  "../../core/Notification": "export const fail = e => globalThis.errors.push(e), notify = k => globalThis.notices.push(k)",
  "../../lang": "export const registerMessages = () => {}, t = k => k",
}
registerHooks({ resolve(specifier, context, next) {
  if (Object.hasOwn(modules, specifier))
    return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(modules[specifier]) }
  return next(specifier === "./Doctor" ? "./Doctor.ts" : specifier, context)
} })
const { androidState } = await import("../../src/modules/Flutter/AndroidState.ts")
const { doctorReport } = await import("../../src/modules/Flutter/Doctor.ts")
const clock = new Map()
const tick = () => new Promise(resolve => setImmediate(resolve))
const reports = []
const client = {
  specific(name) {
    if (name === "doctor") {
      const next = Promise.withResolvers()
      reports.push(next)
      return next.promise
    }
    if (name === "androidDevices") return Promise.resolve({ summary: { online: 1 } })
    if (name === "androidReadiness") return Promise.resolve({ checks: [{ key: "sdk", ok: true, value: "/sdk" }] })
    assert.fail(name)
  },
}
Object.assign(globalThis, { notices: [], errors: [], copies: [] })
const original = { setTimeout, clearTimeout }
globalThis.setTimeout = (fn, ms) => {
  const handle = Symbol()
  clock.set(handle, { fn, ms })
  return handle
}
globalThis.clearTimeout = handle => clock.delete(handle)
function expire() {
  assert.equal(clock.size, 1)
  const [handle, entry] = clock.entries().next().value
  assert.equal(entry.ms, 45_000)
  clock.delete(handle)
  entry.fn()
  assert.equal(notices.at(-1), "flutterAndroid.timeout")
}
const state = androidState(client, () => true)
try {
  const general = doctorReport(client)
  state.refresh()
  await tick()
  assert.equal(reports.length, 1, "General and Android share a current doctor request")
  assert.equal(state.sdk(), "/sdk")
  assert.equal(state.devices.data().summary.online, 1)
  expire()
  assert.equal(state.doctor.loading(), false)
  assert.equal(reports.length, 1, "a timeout alone must not retry")
  const retry = state.doctor.load()
  assert.equal(reports.length, 2, "an explicit retry starts a fresh report")
  const fresh = doctorReport(client)
  reports[0].resolve({ raw: "old", items: [] })
  await general
  await tick()
  assert.equal(state.doctor.data(), undefined)
  assert.equal(state.doctor.loading(), true)
  assert.equal(doctorReport(client), fresh, "old finally cannot drop the new request")
  const report = { raw: "new\n诊断\n", items: [] }
  reports[1].resolve(report)
  await retry
  assert.equal(state.doctor.data(), report)
  assert.equal(clock.size, 0)
  await state.copy()
  assert.deepEqual(copies, [report.raw])
  const failed = state.doctor.load()
  reports[2].reject(new Error("probe failure"))
  await failed
  assert.equal(errors.length, 1)
  assert.equal(state.doctor.data(), report)
  assert.equal(state.sdk(), "/sdk")
  assert.equal(state.devices.data().summary.online, 1)
  const late = state.doctor.load()
  expire()
  const newer = state.doctor.load()
  reports[4].resolve({ raw: "latest", items: [] })
  await newer
  reports[3].resolve({ raw: "late", items: [] })
  await late
  assert.equal(state.doctor.data().raw, "latest")
  const delayed = state.doctor.load()
  expire()
  reports[5].resolve({ raw: "late without retry", items: [] })
  await delayed
  assert.equal(state.doctor.data().raw, "late without retry")
  const closed = state.doctor.load()
  state.dispose()
  reports[6].resolve({ raw: "after close", items: [] })
  await closed
  assert.equal(clock.size, 0)
  assert.equal(state.doctor.data().raw, "late without retry")
} finally {
  state.dispose()
  Object.assign(globalThis, original)
}
console.log("PASS Flutter doctor sharing, timeout, explicit retry, stale probes, copy and disposal")
