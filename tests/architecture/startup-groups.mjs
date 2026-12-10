import assert from "node:assert/strict"
import { registerHooks } from "node:module"
const fake = "export const signal=v=>{const f=()=>v;f.set=x=>v=x;f.update=fn=>v=fn(v);return f}"
registerHooks({
  resolve(id, ctx, next) {
    return id === "nsh"
      ? { url: "data:text/javascript," + encodeURIComponent(fake), shortCircuit: true }
      : next(id, ctx)
  },
})
const { GroupModel } = await import("../../src/modules/StartupGroup/Model.ts")
const row = (id, path = "/projects/" + id) => ({
  id,
  projectPath: path,
  projectId: id,
  type: "language-project",
  module: "language",
})
const group = {
  id: "group",
  name: "Services",
  items: ["api", "stale", "changed", "web", "worker"].map((id) => row(id)),
}
const snapshot = { groups: [group], defaultStartupGroupId: "group", revision: "1" }
const calls = [],
  states = new Map()
let failure, waitFor, release
const targets = () =>
  ["api", "changed", "web", "worker"].map((id) => ({
    kind: "language-project",
    identity: id,
    path: id === "changed" ? "/relocated" : "/projects/" + id,
    label: id,
    state: () => states.get(id) ?? "stopped",
    async run(action, interactive) {
      calls.push([id, action, interactive])
      if (waitFor === id) await new Promise((resolve) => (release = resolve))
      if (failure === id) throw new Error("fixture failure " + id)
      states.set(id, action === "start" ? "running" : "stopped")
    },
  }))
const model = new GroupModel({ read: async () => snapshot }, () => [
  { typeFlag: "language", startupTargets: async () => targets() },
])
assert.equal(await model.load(), true)
const outcomes = () => model.results().map((row) => row.outcome)
failure = "web"
assert.equal(await model.run("group", "start", undefined, false), false)
assert.deepEqual(outcomes(), ["started", "invalid", "invalid", "failed", "not-run"])
assert.deepEqual(calls, [
  ["api", "start", false],
  ["web", "start", false],
])
group.continueOnFailure = true
assert.equal(await model.run("group", "start"), false)
assert.deepEqual(outcomes(), ["skipped", "invalid", "invalid", "failed", "started"])
states.set("web", "running")
assert.equal(await model.run("group", "stop"), false)
assert.deepEqual(outcomes(), ["stopped", "failed", "invalid", "invalid", "stopped"])
assert.equal(states.get("web"), "running")
failure = undefined
waitFor = "api"
const flight = model.run("group", "start", "api")
while (!release) await new Promise((resolve) => setImmediate(resolve))
assert.equal(model.state(row("api")), "executing")
assert.equal(await model.run("group", "stop", "web"), false)
assert.equal(await model.stopForHide(async () => true), false)
release()
assert.equal(await flight, true)
waitFor = undefined
assert.equal(await model.stopForHide(async () => false), false)
assert.equal(states.get("api"), "running")
assert.equal(await model.stopForHide(async () => true), true)
assert.equal(states.get("api"), "stopped")
assert.equal(states.get("web"), "stopped")
console.log(
  "PASS startup groups, stable identities, ordered outcomes, interaction intent, exclusion and hide",
)
