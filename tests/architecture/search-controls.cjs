// Drive the real discovery, selection, service and group controllers. Only the
// native bridge, clock, signals and on-disk version store are replaced here.
const assert = require("node:assert/strict")
const { test } = require("node:test")
const { readFileSync } = require("node:fs")
const { resolve, dirname } = require("node:path")
const { createRequire } = require("node:module")
const ts = createRequire(resolve("../FlyEnv/package.json"))("typescript")
const tick = () => new Promise(resolve => setImmediate(resolve))
const signal = value => Object.assign(() => value, {
  set: next => { value = next }, update: change => { value = change(value) },
})
const old = "/older/bin", next = "/newer/bin"
const stopped = { state: "stopped", pid: null, bin: null, generation: 0, error: null }
const running = bin => ({ state: "running", pid: bin === old ? 501 : 502, bin, generation: 2, error: null })

async function setup({ initial = stopped, onSwitch, onStop, check, restart, status, optIn = true, issues = [], includeUnrecognized, onScanned, onSelectionLoaded } = {}) {
  const errors = [], calls = [], timers = new Map(), cache = new Map()
  let state = initial, settings = { selected: old, dirs: [], notes: {} }
  const selected = () => settings.selected
  const mocks = {
    nsh: { signal, untracked: read => read() },
    "../../bridge": {
      async request(method, change) {
        if (method === "examplePreferences.get") return settings
        assert.equal(method, "examplePreferences.saveChecked")
        assert.deepEqual(change.expected, settings)
        calls.push(["select", change.value.selected])
        return settings = change.value
      },
    },
    "../../core/Notification": { fail: e => errors.push(e), notify() {} },
    "../../lang/index": { t: key => key },
    "../../lang": { t: key => key },
    "../ServiceManager/ManagedRemoval": { managedRemoval: () => ({}) },
  }
  function load(path) {
    if (cache.has(path)) return cache.get(path)
    const js = ts.transpileModule(readFileSync(path + ".ts", "utf8"), {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText
    const exports = {}
    cache.set(path, exports)
    Function("exports", "require", "setTimeout", "clearTimeout", js)(exports,
      key => mocks[key] ?? load(resolve(dirname(path), key)),
      (fn, ms) => { const token = {}; timers.set(token, { fn, ms }); return token },
      token => timers.delete(token))
    return exports
  }
  const { serviceInstallationTable } = load(resolve("src/components/ServiceManager/Installations"))
  const { ownedServiceControls } = load(resolve("src/core/Module/OwnedServiceControls"))
  const rows = [old, next].map((bin, i) => ({ bin, version: "1." + i, installDir: dirname(bin) }))
  const client = {
    status: async () => status ? status(state) : state,
    scanReport: async () => ({ items: rows, error: null, issues }),
    chooseScanDirectory: async hidden => hidden,
    control: async (action, bin, interactive) => {
      calls.push([action, bin, interactive])
      return state = action === "start" ? running(bin) : stopped
    },
    startVersion: async bin => {
      calls.push(["boundStart", bin])
      return state = running(bin)
    },
    stopVersion: async bin => {
      calls.push(["boundStop", bin])
      assert.equal(bin, state.bin)
      if (onStop) return onStop(value => { state = value })
      return state = stopped
    },
    check,
    restartSaved: restart,
  }
  const { list, provider } = serviceInstallationTable("example", "Example", client, () => true, {
    onScanned, onSelectionLoaded,
    selectAfterStop: optIn, restartEachSave: optIn, showHidden: optIn,
    switchVersion: async (bin, interactive) => {
      calls.push(["switch", bin, interactive])
      if (!onSwitch) return state = running(bin)
      return onSwitch(value => { state = value })
    },
  })
  const controls = ownedServiceControls(list, list.scan, optIn
    ? { switchVersion: true, selectOnStart: true, sidebarReasons: true, hideRunningWhileBusy: true,
        unrecognized: includeUnrecognized === undefined ? undefined : {
          candidate: includeUnrecognized, message: () => "version not found",
        } } : undefined)
  const [, target] = await controls.startupTargets()
  return { selected, errors, calls, list, provider, controls, target, timers, load,
    fire: async (count = 1) => {
      assert.equal(timers.size, count)
      const [[id, task]] = timers
      timers.delete(id)
      assert.equal(task.ms, 800)
      task.fn()
      await tick()
    } }
}

test("sidebar initialization distinguishes loading, busy, and a known empty list", async () => {
  const { load, controls } = await setup()
  const { lazyService } = load(resolve("src/core/Module/LazyService"))
  for (const loadingReason of ["sidebarSwitch.loading", undefined]) {
    let created = 0
    const owner = lazyService({ isService: true, capabilities: ["service"], loadingReason }, () => {
      created++
      return { ...controls, initialize: async () => true }
    })
    assert.equal(owner.service.disabled(), false)
    assert.equal(owner.service.disabledReason(), undefined)
    assert.equal(created, 0)
    const loading = owner.initialize()
    assert.equal(owner.service.disabled(), true)
    assert.equal(owner.service.disabledReason(), loadingReason ?? "loading")
    await loading
    assert.equal(created, 1)
    assert.equal(owner.service.disabledReason(), controls.service.disabledReason())
  }
})

test("page entry checks the current choice independently of background scans", async () => {
  const { load } = await setup()
  const { versionTabs } = load(resolve("src/components/VersionManager/Navigation"))
  const navigation = versionTabs(true, "pageEntry")
  navigation.scanned("") // startup group scans, then saves its first version
  navigation.enter(() => old)
  assert.equal(navigation.tab(), "service")
  navigation.choose("logs")
  navigation.enter(() => next)
  assert.equal(navigation.tab(), "logs")
  navigation.scanned("")
  assert.equal(navigation.tab(), "logs")
  navigation.enter(() => "")
  assert.equal(navigation.tab(), "versions")
  navigation.choose("service")
  navigation.scanned("")
  assert.equal(navigation.tab(), "service")
  navigation.enter(() => "")
  assert.equal(navigation.tab(), "versions")

  for (const manual of [false, true]) {
    const pending = versionTabs(true, "pageEntry")
    pending.enter(() => "")
    if (manual) pending.choose("config")
    pending.scanned("")
    pending.scanned(old)
    assert.equal(pending.tab(), manual ? "config" : "versions")
  }
  // The other providers keep their original one-time scan policy.
  const prior = versionTabs(true)
  prior.scanned("")
  assert.equal(prior.tab(), "versions")
  prior.choose("logs")
  prior.scanned("")
  assert.equal(prior.tab(), "logs")
})

test("local Static flags settle before publishing the scan selection", async () => {
  const log = []
  const pending = Promise.withResolvers()
  const setupScan = setup({
    onScanned: async () => {
      log.push("checking")
      await pending.promise
      log.push("checked")
    },
    onSelectionLoaded: () => log.push("selection"),
  })
  await tick()
  assert.deepEqual(log, ["checking"])
  pending.resolve()
  const { list } = await setupScan
  assert.deepEqual(log, ["checking", "checked", "selection"])
  assert.equal(list.fetching(), false)
})

test("desktop release queries clear rows, empty on network errors and retain validation errors", async t => {
  const fixture = await setup()
  const { parallelArchiveSource } = fixture.load(resolve("src/components/VersionManager/ParallelArchiveSource"))
  let reply = Promise.withResolvers()
  let calls = 0
  const client = { catalog: () => { calls++; return reply.promise } }
  const settings = { module: "example", label: "Example", localRemoval: async () => null }
  const { source } = parallelArchiveSource(client, fixture, {
    ...settings, query: { clear: true, emptyOnError: e => e.code === "network" },
  })
  const row = { version: "1.0", url: "fixture", installed: false }
  const failure = Object.assign(Error("offline"), { code: "network" })
  const log = t.mock.method(console, "error", () => {})
  source.enter()
  await tick()
  assert.equal(source.loading(), true)
  reply.reject(failure)
  await tick()
  assert.equal(source.error(), "")
  assert.deepEqual(source.catalog(), [])
  reply = Promise.withResolvers()
  source.enter()
  reply.resolve([row])
  await tick()
  assert.equal(source.catalog().length, 1)
  reply = Promise.withResolvers()
  const request = source.refresh()
  assert.deepEqual(source.catalog(), [])
  source.enter()
  await tick()
  assert.equal(calls, 3)
  reply.reject(failure)
  await request
  assert.equal(source.error(), "")
  assert.equal(source.loading(), false)
  assert.deepEqual(source.catalog(), [])
  assert.equal(log.mock.calls.length, 2)
  reply = Promise.withResolvers()
  source.enter()
  reply.reject(Object.assign(Error("bad release"), { code: "metadata" }))
  await tick()
  assert.equal(source.error(), "bad release")
  source.dispose()

  const other = parallelArchiveSource(client, fixture, settings).source
  reply = Promise.withResolvers()
  other.enter()
  reply.resolve([row])
  await tick()
  reply = Promise.withResolvers()
  const refresh = other.refresh()
  reply.reject(failure)
  await refresh
  assert.equal(other.catalog().length, 1)
  assert.equal(other.error(), "offline")
  other.dispose()
})

test("a supplementary local read never blocks on a feed or reports a failed service scan", async t => {
  const fixture = await setup()
  const { parallelArchiveSource } = fixture.load(resolve("src/components/VersionManager/ParallelArchiveSource"))
  const row = { version: "1.0", url: "fixture", installed: false }
  let reads = 0, pending
  const client = { catalog: async () => { reads++; return pending ? pending.promise : [row] } }
  let lookup = async () => [{ ...row, installed: true }]
  const { source, syncInstalled } = parallelArchiveSource(client, fixture, {
    module: "example", label: "Example", localReleases: () => lookup(),
    query: { clear: true, emptyOnError: error => error.code === "network" },
    onError: error => fixture.errors.push(error),
  })
  await syncInstalled()
  assert.equal(reads, 0)
  await source.refresh()
  await syncInstalled()
  assert.equal(source.catalog()[0].installed, true)
  assert.equal(reads, 1)
  lookup = async () => { throw Error("denied") }
  t.mock.method(console, "error", () => {})
  await syncInstalled()
  assert.equal(source.catalog()[0].installed, true)
  assert.deepEqual(fixture.errors, [])
  pending = Promise.withResolvers()
  const loading = source.refresh()
  assert.deepEqual(source.catalog(), [])
  lookup = async () => [{ ...row, installed: true }]
  let settled = false
  const scanning = syncInstalled().then(() => { settled = true })
  await tick()
  assert.equal(settled, true)
  pending.resolve([row])
  await Promise.all([loading, scanning])
  await tick()
  assert.equal(source.catalog()[0].installed, true)
  assert.equal(reads, 2)
  let localReads = 0
  lookup = async () => { localReads++; return [row] }
  for (const code of ["network", "invalid_archive"]) {
    pending = Promise.withResolvers()
    const refresh = source.refresh()
    await syncInstalled()
    pending.reject(Object.assign(Error(code), { code }))
    await refresh
    await tick()
    assert.deepEqual(source.catalog(), [])
    assert.equal(localReads, 0)
  }
  source.dispose()
})

test("cold group selects its version, a switch replaces the service, and Stop stays bound", async () => {
  const cold = await setup()
  await cold.target.run("start", false)
  assert.deepEqual(cold.calls, [["select", next], ["start", next, false]])
  await cold.target.run("stop", false)
  assert.deepEqual(cold.calls.at(-1), ["boundStop", next])
  assert.equal(cold.selected(), next)
  const active = await setup({ initial: running(old) })
  await active.target.run("start", true)
  assert.deepEqual(active.calls, [["switch", next, true], ["select", next]])
  assert.equal(active.list.selected(), next)
})

test("failed replacement never steals selection from a live, stopping or recovered service", async () => {
  for (const state of [running(old), { ...running(old), state: "stopping" },
    { ...running(old), generation: 3 }, { ...stopped, state: "error" }, stopped]) {
    const app = await setup({ initial: running(old), onSwitch: update => {
      update(state)
      throw Error("failed")
    } })
    await assert.rejects(app.target.run("start", false))
    assert.equal(app.selected(), state.pid ? old : next)
    assert.equal(app.list.selected(), app.selected())
    assert.equal(app.errors[0].message, "failed")
  }
})

test("group preference changes and the hidden directory flag remain opt-in", async () => {
  const app = await setup({ optIn: false })
  await app.target.run("start", false)
  assert.deepEqual(app.calls, [["boundStart", next]])
  assert.equal(app.selected(), old)
  assert.equal(await app.provider.directories.choose(), undefined)
  const busy = await setup({ optIn: false, initial: running(old) })
  await assert.rejects(busy.target.run("start", true), /already running/)
  assert.equal(busy.selected(), old)
  const search = await setup()
  assert.equal(await search.provider.directories.choose(), true)
  search.list.selected.set("")
  assert.equal(search.controls.service.disabledReason(), "sidebarSwitch.selectVersion")
  search.list.installations.set([])
  assert.equal(search.controls.service.disabledReason(), "sidebarSwitch.installVersion")
  search.list.serviceBusy.set(true)
  assert.equal(search.controls.service.disabledReason(), "sidebarSwitch.busy")
})

test("stop keeps its owner across a poll, timeout and retry without changing the selected version", async () => {
  for (const optIn of [true, false]) {
    let failStop, finishCheck
    const app = await setup({ optIn, initial: running(old),
      check: () => new Promise(resolve => { finishCheck = resolve }),
      onStop(update) {
        update({ ...running(old), state: "stopping" })
        return new Promise((resolve, reject) => {
          if (failStop) { update(stopped); resolve(stopped); return }
          failStop = () => { update(running(old)); reject(Error("timeout")) }
        })
      },
    })
    const service = app.controls.service
    const checking = app.list.serviceAction("check", old)
    assert.equal(service.running(), true)
    finishCheck({ output: "OK" })
    await checking
    const stop = app.list.serviceAction("stop", old, true)
    assert.equal(service.disabled(), true)
    assert.equal(service.running(), !optIn)
    await app.list.refreshStatus()
    assert.equal(service.running(), !optIn)
    assert.equal(app.list.service().pid, 501)
    assert.equal(app.controls.monitor(), true)
    failStop()
    assert.equal(await stop, false)
    await app.list.refreshStatus()
    assert.equal(service.disabled(), false)
    assert.equal(service.running(), true)
    assert.equal(app.list.service().pid, 501)
    const [owner] = await app.controls.startupTargets()
    assert.equal(owner.state(), "running")
    assert.equal(await app.list.serviceAction("stop", old, true), true)
    assert.equal(service.running(), false)
    assert.equal(app.selected(), old)
    assert.deepEqual(app.calls, [["boundStop", old], ["boundStop", old]])
  }
})

// FlyEnv c39c72d Conf/setup.ts. Service failures resolve with a message in
// the renderer, even though Rust surfaces them as a rejected bridge request.
test("each backend failure is terminal, only an unexpected rejection retries once", async () => {
  for (const code of ["ready", "stopping", "busy", "cancelled", "native_error", "reply", "superseded", "closed", "closing", undefined]) {
    let runs = 0
    const app = await setup({ initial: running(old), restart: async (bin, generation) => {
      assert.deepEqual([bin, generation], [old, 2])
      runs++
      if (code === "reply") return { ...stopped, error: "bind" }
      throw Object.assign(Error(code), { code })
    } })
    await app.list.saveWithRestart(async () => ({ revision: "after" }))("value", "before")
    await app.fire()
    if (!code) await app.fire()
    assert.equal(runs, code ? 1 : 2, code)
    assert.equal(app.errors.length, ["superseded", "closed", "closing"].includes(code) ? 0 : 1, code)
    assert.equal(app.timers.size, 0, code)
    assert.equal(app.controls.service.disabled(), false)
  }
})

const changed = async () => ({ revision: "after" })

test("saved restarts immediately lock all service actions, including Restart Now", async () => {
  for (const direct of [true, false]) {
    let finish
    const app = await setup({ initial: running(old), restart: () => new Promise(resolve => { finish = resolve }) })
    const [owner] = await app.controls.startupTargets()
    const save = app.list.saveWithRestart(changed)
    let action
    if (direct) action = app.list.restartSaved(old, 2)
    else {
      await save("value", "before")
      assert.equal(app.list.serviceBusy(), false)
      await app.fire()
    }
    for (const phase of ["running", "stopping", "starting"]) {
      app.list.service.set({ ...running(old), state: phase })
      assert.equal(app.controls.service.disabled(), true)
      assert.equal(app.controls.service.running(), false)
      assert.equal(app.controls.service.fetching(), true)
      assert.equal(app.controls.service.disabledReason(), "sidebarSwitch.busy")
      assert.equal(app.provider.service.busy(), true)
      assert.equal(app.list.changingService(), true)
      assert.equal(owner.state(), "executing")
      assert.equal(await app.list.serviceAction("stop", old), false)
      assert.equal(await app.list.groupControl("stop"), false)
    }
    finish({ ...running(old), generation: 3 })
    await action
    await tick()
    assert.equal(app.controls.service.running(), true)
    assert.equal(app.list.serviceBusy(), false)
    assert.equal(owner.state(), "running")
    assert.equal(app.list.service().generation, 3)
    assert.equal(app.calls.length, 0)
  }
})

test("each committed edit has an 800ms deadline, concurrent requests share the running operation", async () => {
  for (const overlap of [false, true]) {
    const pending = []
    const app = await setup({ initial: running(old), restart: (_, generation) =>
      new Promise(resolve => pending.push({ generation, resolve })) })
    const save = app.list.saveWithRestart(changed)
    await save("first", "before")
    await save("second", "before")
    assert.equal(app.timers.size, 2)
    await app.fire(2)
    assert.equal(pending.length, 1)
    if (overlap) await app.fire()
    pending[0].resolve({ ...running(old), generation: 3 })
    await tick()
    if (!overlap) {
      await app.fire()
      pending[1].resolve({ ...running(old), generation: 4 })
      await tick()
    }
    assert.deepEqual(pending.map(p => p.generation), overlap ? [2] : [2, 3])
    assert.equal(app.timers.size, 0)
  }
})

// Conf/setup.ts arms a timer per completed save. ModuleInstalledItem.stop()
// joins a stop, but waits on an active start before attempting a new stop.
for (const phase of ["stopping", "starting"]) {
  test("a second deadline while " + phase + " updates only its editor's save time", async t => {
    t.mock.timers.enable({ apis: ["Date"], now: 1000 })
    for (const reopened of [false, true]) for (const later of ["none", "before", "after"]) {
      const calls = []
      const app = await setup({ initial: running(old), restart: (_, generation) =>
        new Promise(resolve => calls.push({ generation, resolve })) })
      const save = app.list.saveWithRestart(changed)
      await save("first", "before")
      t.mock.timers.tick(200)
      if (reopened) app.list.beginConfigEditor()
      await save("second", "before")
      t.mock.timers.tick(600)
      await app.fire(2)
      app.list.service.set({ ...running(old), state: phase, generation: phase === "starting" ? 3 : 2 })
      t.mock.timers.tick(90)
      if (later === "before") await save("third", "before")
      t.mock.timers.tick(110)
      await app.fire()
      t.mock.timers.tick(20)
      if (later === "after") await save("third", "before")
      assert.equal(calls.length, 1)
      assert.equal(app.timers.size, 0)
      calls[0].resolve({ ...running(old), generation: 3 })
      await tick()
      if (phase === "starting") {
        assert.equal(calls.length, 2)
        assert.equal(app.list.serviceBusy(), true)
        assert.equal(app.timers.size, 0)
        calls[1].resolve({ ...running(old), generation: 4 })
        await tick()
      }
      assert.equal(app.list.serviceBusy(), false)
      const expected = phase === "starting" ? [2, 3] : [2]
      if (later === "after") {
        await app.fire()
        expected.push(expected.at(-1) + 1)
        calls.at(-1).resolve({ ...running(old), generation: expected.at(-1) + 1 })
        await tick()
      }
      assert.deepEqual(calls.map(call => call.generation), expected)
      assert.equal(app.timers.size, 0)
    }
  })
}

test("a deadline samples the live startup phase and follows only a confirmed matching process", async () => {
  for (const outcome of ["started", "failed", "superseded", "changed", "invalidated", "switched"]) {
    const calls = []
    const state = running(old)
    const app = await setup({ initial: state, restart: (_, generation) =>
      new Promise((resolve, reject) => calls.push({ generation, resolve, reject })) })
    const save = app.list.saveWithRestart(changed)
    await save("first", "before")
    await save("second", "before")
    await app.fire(2)
    app.list.service.set({ ...state, state: "stopping" }) // heartbeat predates startup
    Object.assign(state, { state: "starting", generation: 3, pid: null })
    await app.fire()
    if (outcome === "invalidated") app.list.invalidate()
    if (outcome === "switched") app.list.selected.set(next)
    if (outcome === "failed" || outcome === "superseded") calls[0].reject({ code: outcome })
    else calls[0].resolve({ ...running(old), generation: outcome === "changed" ? 4 : 3 })
    await tick()
    assert.deepEqual(calls.map(call => call.generation), outcome === "started" ? [2, 3] : [2])
    if (outcome === "started") {
      calls[1].resolve({ ...running(old), generation: 4 })
      await tick()
    }
    assert.equal(app.timers.size, 0)
    assert.equal(app.list.serviceBusy(), false)
  }
})

test("a late phase observation can follow only its own successful restart without locking controls", async () => {
  for (const reply of ["confirmed", "failed", "wrong", "read-error", "changed", "cancelled"]) {
    const calls = []
    let phase
    const app = await setup({ initial: running(old), status: current => phase?.promise ?? current,
      restart: (_, generation) => new Promise((resolve, reject) => calls.push({ generation, resolve, reject })) })
    const save = app.list.saveWithRestart(changed)
    await save("first", "before")
    await save("second", "before")
    await app.fire(2)
    app.list.service.set({ ...running(old), state: "stopping" })
    phase = Promise.withResolvers()
    await app.fire()
    if (reply === "failed") calls[0].reject({ code: "ready" })
    else calls[0].resolve({ ...running(old), generation: 3 })
    await tick()
    assert.equal(app.list.serviceBusy(), false)
    if (reply === "cancelled") app.list.invalidate()
    if (reply === "changed") app.list.service.set({ ...running(old), generation: 4 })
    if (reply === "read-error") phase.reject(Error("status unavailable"))
    else phase.resolve({ ...running(old), state: "starting", generation: reply === "wrong" ? 9 : 3 })
    await tick()
    assert.deepEqual(calls.map(call => call.generation), reply === "confirmed" ? [2, 3] : [2])
    if (reply === "confirmed") {
      calls[1].resolve({ ...running(old), generation: 4 })
      await tick()
    }
    assert.equal(app.list.serviceBusy(), false)
    assert.equal(app.timers.size, 0)
  }
})

test("only a later commit from the same document queues another restart during stop or start", async t => {
  t.mock.timers.enable({ apis: ["Date"], now: 1000 })
  for (const result of ["running", "ready"]) {
    for (const edit of ["same", "other", "reopened", "same-tick", "unchanged", "failed"]) {
      const pending = []
      const app = await setup({ initial: running(old), restart: (_, generation) =>
        new Promise((resolve, reject) => pending.push({ generation, resolve, reject })) })
      const save = app.list.saveWithRestart(async text => {
        if (text === "failed") throw Error("write")
        return text === "unchanged" ? { revision: "before" } : changed()
      })
      await save("first", "before")
      await app.fire()
      if (edit !== "same-tick") t.mock.timers.tick(40)
      if (edit === "reopened") app.list.beginConfigEditor()
      if (edit === "failed") await assert.rejects(save(edit, "before"))
      else await (edit === "other" ? app.list.saveWithRestart(changed) : save)(edit, "before")
      assert.equal(app.timers.size, 0)
      if (result === "running") pending[0].resolve({ ...running(old), generation: 3 })
      else pending[0].reject({ code: "ready" })
      await tick()
      if (edit === "same") {
        await app.fire()
        assert.equal(pending[1].generation, result === "running" ? 3 : 2)
        pending[1].resolve({ ...running(old), generation: 4 })
        await tick()
      }
      assert.equal(pending.length, edit === "same" ? 2 : 1)
      assert.equal(app.errors.length, result === "running" ? 0 : 1)
      assert.equal(app.timers.size, 0)
    }
  }
})

test("a save completed during manual stop is not queued, an edit committed after a failed stop is", async () => {
  for (const mode of ["during", "after", "stopped", "superseded", "switched"]) {
    let rejectStop, finishWrite
    const app = await setup({ initial: running(old), restart: async () => running(old),
      onStop: () => new Promise((_, reject) => { rejectStop = reject }) })
    const save = app.list.saveWithRestart(() => new Promise(resolve => { finishWrite = resolve }))
    const stop = mode === "superseded" ? undefined : app.list.serviceAction("stop", old, true)
    const write = save("edit", "before")
    if (mode === "during") { finishWrite(changed()); await write }
    const stopping = stop ?? app.list.serviceAction("stop", old, true)
    rejectStop(Error("timeout"))
    await stopping
    await tick()
    if (mode === "stopped") app.list.service.set(stopped)
    if (mode === "switched") app.list.selected.set(next)
    finishWrite(changed())
    await write
    assert.equal(app.timers.size, mode === "after" ? 1 : 0, mode)
    if (mode === "after") await app.fire()
  }
})

// StartupGroupRuntime lists enabled installations as version || bin. Keeping
// that identity in the editor must never run an unverified binary or stop the
// current service while attempting to replace it.
test("the group editor keeps eligible unknown version paths, without granting lifecycle access", async () => {
  const issue = {
    bin: "/bad/bin", installDir: "/bad", source: "custom",
    error: { code: "version", message: "no version" },
  }
  const rejected = { ...issue, installDir: "/unsafe", bin: "/unsafe/bin", error: { code: "ownership" } }
  for (const includeUnrecognized of [true, false, undefined]) {
    const app = await setup({ issues: [issue, rejected], includeUnrecognized, initial: running(old) })
    const targets = await app.controls.startupTargets()
    assert.equal(targets.length, includeUnrecognized === undefined ? 2 : 3)
    assert.equal(app.list.installations().length, 2)
    if (includeUnrecognized !== undefined) {
      const target = targets[2]
      assert.equal(target.bin, issue.bin)
      assert.equal(target.label, issue.bin)
      assert.equal(target.identity, issue.installDir)
      assert.equal(target.state(), "stopped")
      assert.equal(target.candidate, includeUnrecognized)
      await assert.rejects(target.run("start", false), /version not found/)
      await assert.rejects(target.run("stop", false))
    }
    assert.equal(app.selected(), old)
    assert.equal(app.list.service().pid, 501)
    assert.deepEqual(app.calls, [])
  }
})

// StartupGroupRuntime resolves a saved path even when enable=false excludes
// it from the editor. A missing path and an unknown version have different
// outcomes, including whether to start the next member.
test("a matched version failure respects the group policy, a missing path remains invalid", async () => {
  const issue = { bin: "/bad/bin", installDir: "/bad", error: { code: "version", message: "no banner" } }
  for (const candidate of [true, false]) {
    const app = await setup({ issues: [issue], includeUnrecognized: candidate })
    const { GroupModel } = app.load(resolve("src/modules/StartupGroup/Model"))
    for (const missing of [false, true]) for (const keep of [false, true]) {
      const actions = []
      const rows = [
        { id: "a", type: "service-version", module: "example", versionPath: missing ? "/gone" : "/bad" },
        { id: "b", type: "service-version", module: "next", versionPath: "/next" },
      ]
      const group = { id: "g", items: rows, continueOnFailure: keep }
      const model = new GroupModel({ read: async () => ({ groups: [group] }) }, () => [
        { typeFlag: "example", ...app.controls },
        { typeFlag: "next", startupTargets: async () => [{
          identity: "/next", kind: "service-version", state: () => "stopped",
          run: async action => { actions.push(action) },
        }] },
      ])
      assert.ok(await model.load())
      assert.equal(model.candidates().some(c => c.item.versionPath === "/bad"), candidate)
      assert.equal(model.state(rows[0]), missing ? "invalid" : "stopped")
      assert.equal(await model.run("g", "start"), missing)
      assert.deepEqual(model.results().map(row => row.outcome), [
        missing ? "invalid" : "failed", (missing || keep) ? "started" : "not-run",
      ])
      assert.equal(model.results()[0].error, missing ? undefined : "version not found")
      assert.deepEqual(actions, (missing || keep) ? ["start"] : [])
      assert.ok(await model.run("g", "stop"))
      assert.deepEqual(model.results().map(row => row.outcome), ["skipped", missing ? "invalid" : "skipped"])
      assert.deepEqual(app.calls, [])
    }
  }
})
