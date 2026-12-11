import assert from "node:assert/strict"
import { registerHooks } from "node:module"
const fake = "export const signal=v=>{const f=()=>v;f.set=x=>v=x;f.update=fn=>v=fn(v);return f}"
registerHooks({
  resolve(id, ctx, next) {
    if (id === "../../lang/index")
      return { url: "data:text/javascript,export const t=k=>k", shortCircuit: true }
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

const { createGroupPower } = await import("../../src/modules/StartupGroup/Power.ts")
const powerMembers = ["offline", "database"].map((module) => ({
  type: "service-version",
  id: module,
  module,
  versionPath: "/install/" + module,
}))
const powerGroup = { id: "db", name: "Databases", continueOnFailure: true, items: powerMembers }
const powerSnapshot = { groups: [powerGroup], revision: "1", defaultStartupGroupId: powerGroup.id }
let visible = true, brokenSource = false, brokenState = false, brokenStore = false
let reads = 0, databaseRunning = false
const dispatch = [], alerts = []
const sourceModules = powerMembers.map((item) => ({
  typeFlag: item.module,
  async startupTargets() {
    if (item.module === "offline" && brokenSource) throw Error("scan failed")
    return [{
      kind: item.type,
      identity: item.versionPath,
      state() {
        if (item.module === "offline" && brokenState) throw Error("status failed")
        return item.module === "offline" || databaseRunning ? "running" : "stopped"
      },
      async run(action, interactive) {
        dispatch.push([item.module, action, interactive])
        if (item.module === "database") databaseRunning = action === "start"
      },
    }]
  },
}))
const powerModel = new GroupModel({
  async read() {
    reads++
    if (brokenStore) throw Error("unreadable group snapshot")
    return powerSnapshot
  },
}, () => sourceModules)
const registry = {
  isVisible: (id) => id !== "startup-group" || visible,
  navigation: () => [{
    typeFlag: "legacy",
    service: { running: () => false, disabled: () => false },
    groupControl: async (action) => { dispatch.push(["legacy", action]); return true },
  }],
}
const power = createGroupPower(powerModel, () => registry, (error) => alerts.push(error))
assert.equal(await power.warm(), true)
assert.equal(power.running(), true)
brokenSource = true
const [pageReady, titleReady] = await Promise.all([powerModel.load(), power.warm()])
assert.equal(pageReady && titleReady, true, "valid snapshot remains available after one scan fails")
assert.match(powerModel.error(), /scan failed/)
assert.equal(powerModel.state(powerMembers[0]), "invalid", "a failed refresh revokes old running state")
assert.equal(power.running(), false)
assert.equal(await powerModel.loadCandidates(), false, "incomplete discovery cannot replace editor candidates")
const powerOutcomes = () => powerModel.results().map((result) => [result.id, result.outcome])
powerGroup.continueOnFailure = false
assert.equal(await power.toggle(false), false)
assert.deepEqual(powerOutcomes(), [["offline", "failed"], ["database", "not-run"]])
assert.deepEqual(dispatch, [])
powerGroup.continueOnFailure = true
assert.equal(await power.toggle(false), false)
assert.deepEqual(powerOutcomes(), [["offline", "failed"], ["database", "started"]])
assert.deepEqual(dispatch.splice(0), [["database", "start", false]])
assert.match(alerts.at(-1), /offline.*scan failed/)
assert.equal(await power.toggle(), false)
assert.deepEqual(powerOutcomes(), [["database", "stopped"], ["offline", "failed"]])
assert.deepEqual(dispatch.splice(0), [["database", "stop", true]])
databaseRunning = true
assert.equal(await powerModel.stopForHide(async () => true), false)
assert.deepEqual(dispatch.splice(0), [["database", "stop", true]], "stop verified members before rejecting hide")
brokenStore = true
assert.equal(await power.toggle(), false)
assert.match(alerts.at(-1), /unreadable group snapshot/)
assert.equal(await powerModel.run("db", "start"), false, "a stale group cannot dispatch")
assert.deepEqual(dispatch, [], "a visible but unreadable store cannot dispatch a legacy action")
assert.equal(power.disabled(), false, "the title control can retry a failed snapshot")
const previousReads = reads
visible = false
assert.equal(await power.warm(), true)
assert.equal(await power.toggle(), true)
assert.equal(reads, previousReads, "a hidden group store is independent of visible-service routing")
assert.deepEqual(dispatch.splice(0), [["legacy", "start"]])
brokenSource = brokenStore = false
visible = true
assert.equal(await power.warm(), true)
assert.equal(powerModel.error(), "")
assert.equal(power.running(), true)
brokenState = true
assert.equal(powerModel.state(powerMembers[0]), "invalid")
assert.equal(await power.toggle(), false)
assert.deepEqual(powerOutcomes(), [["offline", "failed"], ["database", "started"]])
assert.deepEqual(dispatch, [["database", "start", true]])
assert.match(alerts.at(-1), /offline.*status failed/)
console.log("PASS title power, per-member preflight and stop, failed snapshot, explicit retry and hidden fallback")

const samePrefix = "/opt/local"
const macportsBins = ["83", "84"].map(minor => samePrefix + "/sbin/php-fpm" + minor)
const oldFpm = {
  id: "legacy-php",
  name: "Legacy MacPorts peer",
  items: [
    { id: "member-84", type: "service-version", module: "php-fpm", versionPath: samePrefix + "/", versionBin: macportsBins[1] },
    { id: "member-83", type: "service-version", module: "php-fpm", versionPath: samePrefix + "/", versionBin: macportsBins[0] },
    { id: "unknown", type: "service-version", module: "php-fpm", versionPath: samePrefix + "/", versionBin: samePrefix + "/sbin/php-fpm85" },
  ],
}
const fpmCalls = []
const fpmStates = new Set()
const fpm = new GroupModel({
  read: async () => ({ groups: [oldFpm], revision: "php", defaultStartupGroupId: oldFpm.id }),
}, () => [{
  typeFlag: "php-fpm",
  startupTargets: async () => macportsBins.map(bin => ({
    kind: "service-version", identity: bin, path: samePrefix, bin, legacyPath: samePrefix, label: bin,
    state: () => fpmStates.has(bin) ? "running" : "stopped",
    async run(action) {
      fpmCalls.push(bin)
      if (action === "start") fpmStates.add(bin)
      else fpmStates.delete(bin)
    },
  })),
}])
assert.equal(await fpm.load(), true)
assert.deepEqual(fpm.candidates().map(({item}) => item.versionPath), macportsBins)
assert.equal(await fpm.run(oldFpm.id, "start"), true)
assert.deepEqual(fpmCalls, [macportsBins[1], macportsBins[0]])
assert.equal(fpm.state(oldFpm.items[2]), "invalid")
console.log("PASS a stored PHP-FPM member in a shared prefix resolves its original binary")
