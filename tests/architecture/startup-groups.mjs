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

const { createAutoStart } = await import("../../src/modules/StartupGroup/AutoStart.ts")
const settle = () => new Promise(resolve => setImmediate(resolve))
function automatic(windows = false) {
  const attempts = []
  const timers = new Set()
  const starts = []
  const owner = createAutoStart({
    windows,
    check: () => new Promise((resolve, reject) => attempts.push({resolve, reject})),
    start: async interactive => { starts.push(interactive); return true },
    schedule(cb, ms) {
      assert.equal(ms, 2000)
      timers.add(cb)
      return () => timers.delete(cb)
    },
  })
  return { owner, attempts, timers, starts, retry() {
    assert.equal(timers.size, 1)
    const [callback] = timers
    timers.delete(callback)
    callback()
  } }
}
{
  const {owner, attempts, starts, timers, retry} = automatic()
  owner.observe(false, true, false)
  owner.observe(true, false, false)
  assert.equal(attempts.length, 0)
  owner.observe(true, true, false)
  owner.observe(true, true, false)
  assert.equal(attempts.length, 1)
  attempts[0].reject(Error("offline"))
  await settle()
  retry()
  attempts[1].resolve(false)
  await settle()
  retry()
  assert.deepEqual(starts, [])
  attempts[2].resolve(true)
  await settle()
  owner.observe(true, true, false)
  assert.deepEqual(starts, [true])
  assert.equal(attempts.length, 3)
  assert.equal(timers.size, 0)
}
for (const windows of [false, true]) {
  const {owner, attempts, starts} = automatic(windows)
  owner.observe(true, true, true)
  owner.observe(true, true, false)
  assert.equal(attempts.length + starts.length, 0, "an already running group consumes startup")
}
{
  const {owner, attempts, starts} = automatic(true)
  owner.observe(true, true, false)
  owner.observe(true, true, false)
  assert.deepEqual(starts, [false], "unattended Windows startup")
  assert.deepEqual(attempts, [])
}
for (const late of [true, false]) {
  const {owner, attempts, starts, timers} = automatic()
  owner.observe(true, true, false)
  if (!late) {
    attempts[0].resolve(false)
    await settle()
    assert.equal(timers.size, 1)
  }
  owner.dispose()
  if (late) attempts[0].resolve(true)
  await settle()
  assert.equal(timers.size + starts.length, 0)
}
{
  dispatch.length = 0
  brokenState = false
  assert.equal(await power.startIfStopped(true), true)
  assert.deepEqual(dispatch, [], "a manual start during the health probe must not be toggled off")
  let running = false
  const legacyPower = createGroupPower(powerModel, () => ({
    isVisible: id => id !== "startup-group",
    navigation: () => [{
      typeFlag: "late",
      service: {running: () => running, disabled: () => false},
      initialize: async () => { running = true; return true },
      groupControl: async () => { dispatch.push("late"); return true },
    }],
  }), error => alerts.push(error))
  assert.equal(await legacyPower.startIfStopped(false), true)
  assert.deepEqual(dispatch, [], "a running legacy service discovered on initialization stays up")
}
console.log("PASS opt-in auto start, silent Unix retries, unattended Windows, late readiness and disposal")

// Exercise actual lazy service readiness. A cold control can be clicked but
// must not start a background privilege poll before every scan settles.
const { lazyService } = await import("../../src/core/Module/LazyService.ts")
for (const scenario of ["empty", "partial", "running", "executing", "failed", "ready"]) {
  const scans = [], completions = [], started = []
  let executing = scenario === "executing"
  const members = ["first", "second"].map((id, i) =>
    lazyService({ typeFlag: id, isService: true, capabilities: ["service"] }, () => ({
      initialize: () => new Promise(resolve => {
        scans.push(id)
        completions[i] = resolve
      }),
      groupControl: async (action, interactive) => { started.push([id, action, interactive]); return true },
      service: {
        running: () => scenario === "running" && i === 1,
        fetching: () => executing && i === 1,
        disabled: () => scenario === "empty" || (i === 1 && scenario !== "running"),
      },
    })),
  )
  const power = createGroupPower(powerModel, () => ({
    isVisible: id => id !== "startup-group",
    navigation: () => members,
  }), () => {})
  const {owner, attempts, timers, starts} = automatic()
  const check = () => {
    const { ready, prepare } = power.automaticState()
    owner.observe(true, ready, ready && power.running())
    return prepare?.()
  }
  const loading = check()
  await settle()
  assert.deepEqual(scans, ["first", "second"])
  completions[0](scenario !== "failed")
  await settle()
  await check()
  assert.equal(attempts.length, 0, "partial discovery must wait")
  completions[1](true)
  await loading
  await check()
  assert.deepEqual(scans, ["first", "second"])
  if (scenario === "executing") {
    assert.equal(attempts.length, 0)
    executing = false
    await check()
  }
  assert.equal(attempts.length, ["empty", "running", "failed"].includes(scenario) ? 0 : 1, scenario)
  assert.deepEqual(started, [])
  assert.deepEqual(starts, [])
  assert.equal(timers.size, 0)
  owner.dispose()
}
console.log("PASS actual cold lazy services, empty, failed, partial, executing and already running")

// Simulate a definite pre-dispatch helper outage at the actual bridge. An
// unattended call must neither ask to install nor replay the failed action.
const nativeCalls = [], prompts = []
globalThis.startupGroupNative = {
  async request(route, body) {
    if (route.endsWith(".status")) return JSON.stringify({ state: "stopped" })
    nativeCalls.push([route, JSON.parse(body)])
    throw new Error(JSON.stringify({ code: "helperUnavailable", message: "helper not reachable" }))
  },
}
registerHooks({
  resolve(id, ctx, next) {
    if (id === "flyenv-native")
      return { url: "data:text/javascript,export const FlyEnv=globalThis.startupGroupNative", shortCircuit: true }
    if (id === "../lang")
      return { url: "data:text/javascript,export const t=k=>k", shortCircuit: true }
    if (["./index", "./SelectedFiles", "./ConfigRestarts", "./StartupTargets"].includes(id))
      return next(id + ".ts", ctx)
    return next(id, ctx)
  },
})
const { onHelperUnavailable } = await import("../../src/bridge/index.ts")
const { ModuleClient } = await import("../../src/bridge/ModuleClient.ts")
const { InstalledController } = await import("../../src/core/Module/ModuleInstalledItem.ts")
const { ownedServiceControls } = await import("../../src/core/Module/OwnedServiceControls.ts")
const { NginxLifecycle } = await import("../../src/modules/Nginx/Lifecycle.ts")
onHelperUnavailable(reason => prompts.push(reason))
for (const wrapped of [false, true]) for (const interactive of [false, true]) {
  const client = new ModuleClient("service")
  const failures = []
  const controller = new InstalledController({
    control: client.control, startVersion: client.startVersion, status: client.status,
    fail: failure => failures.push(failure.code),
  })
  controller.selected.set("/private/server")
  controller.installations.set([{ bin: "/private/server", installDir: "/private", version: "1" }])
  controller.service.set({ state: "stopped" })
  if (wrapped) {
    const lifecycle = new NginxLifecycle(() => Error("timeout"), assert.fail)
    controller.serviceAction = lifecycle.wrap(controller.serviceAction)
  }
  const controls = ownedServiceControls(controller, async () => true)
  controller.fetching.set(true)
  assert.equal(controls.service.fetching(),false,"an independent rescan is not a pending service operation")
  controller.serviceBusy.set(true)
  assert.equal(controls.service.fetching(),true)
  controller.serviceBusy.set(false)
  controller.fetching.set(false)
  assert.equal(await controls.groupControl("start", interactive), false)
  const [target] = await controls.startupTargets()
  await assert.rejects(target.run("start", interactive), /Service operation failed/)
  assert.deepEqual(failures, ["helperUnavailable", "helperUnavailable"])
  assert.deepEqual(nativeCalls.splice(0), [
    ["service.start", {bin: "/private/server"}],
    ["service.startVersion", {bin: "/private/server"}],
  ])
  assert.deepEqual(prompts.splice(0), interactive ? ["helperUnavailable", "helperUnavailable"] : [])
}
delete globalThis.startupGroupNative
console.log("PASS automatic Windows intent through Nginx lifecycle, owned, named and legacy service actions to the native bridge")

const { createStartupSync } = await import("../../src/app/StartupSync.ts")
for (const fails of [false,true]) {
  const agenda = []
  const sync = createStartupSync(true)
  let unblock
  const barrier = new Promise(resolve => { unblock = resolve })
  const run = () => sync.opened(async () => {
    agenda.push("hosts")
    await barrier
    if (fails) throw Error("denied")
  }, error => agenda.push(error.message))
  const initial = run()
  assert.equal(initial,run())
  await Promise.resolve()
  assert.equal(sync.ready(),false)
  assert.deepEqual(agenda,["hosts"])
  unblock()
  await initial
  assert.equal(sync.ready(),true)
  assert.deepEqual(agenda,fails ? ["hosts","denied"] : ["hosts"])
}
const managedByRust = createStartupSync(false)
assert.equal(managedByRust.ready(),true)
await managedByRust.opened(() => assert.fail("unexpected second hosts sync"),assert.fail)
console.log("PASS startup waits for the first hosts attempt and independent failure releases startup")
