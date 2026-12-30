// FlyEnv 043533fa scripts/opensearch-dashboards-renderer-test.ts and
// c39c72d plugins/opensearch/tests/tls.test.ts. No services, Homebrew or OS changes.
const assert = require("node:assert/strict")
const { afterEach, beforeEach, test } = require("node:test")
const { readFileSync } = require("node:fs")
const { resolve } = require("node:path")
const { createRequire } = require("node:module")
const ts = createRequire(resolve("../FlyEnv/package.json"))("typescript")
const tick = () => new Promise(resolve => setImmediate(resolve))
const notices = [], timers = new Map()
let dictionary, language
const modules = {
  nsh: { signal: x => Object.assign(() => x, { set: value => { x = value } }) },
  "../../lang": {
    registerMessages: (_, messages) => { dictionary = messages },
    t: (key, params) => {
      const name = key.slice("opensearch.".length)
      if (language === undefined) return name
      return dictionary[name][language].replace(/\{(\w+)\}/g, (_, key) => params[key])
    },
  },
  "../../core/Notification": {
    showHelperNotice: show => show(),
    messageError: error => notices.push(error?.message ?? error),
    messageSuccess: key => notices.push(modules["../../lang"].t(key)),
    messageWarning: key => notices.push(modules["../../lang"].t(key)),
  },
}
function load(name) {
  const js = ts.transpileModule(readFileSync("src/plugins/OpenSearch/" + name + ".ts", "utf8"), {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  }).outputText
  const exports = {}
  Function("exports", "require", "setTimeout", "clearTimeout", js)(
    exports, key => { assert.ok(modules[key]); return modules[key] },
    (fn, duration) => { const id = {}; timers.set(id, { fn, duration }); return id },
    id => timers.delete(id),
  )
  return exports
}
const { operationError } = modules["./lang"] = load("lang")
const { createDashboards, isLoopbackUrl, runningVersion } = load("DashboardsPanel")
const { createSettings, normalizeOpenSearchPath } = load("Settings")
beforeEach(() => { notices.length = 0; language = undefined })
afterEach(() => { assert.equal(timers.size, 0) })
function timer(duration) {
  const pair = [...timers].find(([, task]) => task.duration === duration)
  assert.ok(pair, duration + "ms timer")
  return pair[0]
}
async function fire(duration) {
  const id = timer(duration)
  const { fn } = timers.get(id)
  timers.delete(id)
  fn()
  await tick()
}

const row = { bin: "/brew/bin/opensearch", installDir: "/brew/", version: "3.9.0" }
const service = { state: "running", bin: row.bin, pid: 74, generation: 9 }
const url = "http://127.0.0.1:5601/"
function setup(operations = {}) {
  const calls = [], launches = []
  const state = { row, service, busy: false, confirm: false, dirty: false, loads: 0, prompts: 0 }
  const list = {
    current: () => state.row, service: () => state.service, serviceBusy: () => state.busy,
    serviceErrorReported(error, response) { state.reported = [error.message, response] },
    async refreshAfterService() { state.refreshed = true; return true },
    restartSaved: (bin, generation) => request("restart", { bin, generation }),
  }
  const request = (name, args) => {
    calls.push([name, args])
    return operations[name](args)
  }
  const client = { specific: request }
  const dashboards = createDashboards(client, () => runningVersion(state.service, [row], state.busy),
    async address => { launches.push(address); return { opened: true } })
  const settings = createSettings(client, list, async () => { state.prompts++; return state.confirm })
  const doc = {
    dirty: () => state.dirty, saving: () => false, loading: () => false,
    load: async () => { state.loads++ },
  }
  const binding = settings.bind(row, doc)
  settings.defaults({ caCert: "/ca.crt", caKey: "/ca.key" })
  return { calls, launches, state, settings, binding, dashboards, doc }
}

test("running row requires a real idle service with complete installation and PID", async () => {
  for (const pid of [null, 0, -1, 1.5, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
    assert.equal(runningVersion({ ...service, pid }, [row], false), undefined)
  }
  for (const patch of [{ bin: "" }, { installDir: "" }, { version: "" }]) {
    assert.equal(runningVersion(service, [{ ...row, ...patch }], false), undefined)
  }
  const { dashboards, state, calls } = setup()
  state.busy = true
  await dashboards.open()
  assert.deepEqual(notices, ["dashboardsNoRunningVersion"])
  assert.deepEqual(calls, [])
})

test("strict HTTP loopback authority", () => {
  for (const address of [url, "http://localhost/", "http://[::1]:5601/app?q=a"]) assert.ok(isLoopbackUrl(address))
  for (const address of [null, "", "https://localhost", "http://127.0.0.1@evil.example", "http://localhost.evil",
    "http://localhost\\@host", "http://127.0.0.2", "http://localhost:65536", "http://[::1]#\n", "file:///tmp"]) {
    assert.ok(!isLoopbackUrl(address), address)
  }
})

test("two phases deduplicate clicks, pin actual running row and preserve empty generation", async () => {
  const prepare = Promise.withResolvers()
  const { dashboards, state, calls, launches } = setup({
    prepareDashboards: () => prepare.promise, openDashboards: async () => url,
  })
  const op = dashboards.open()
  assert.equal(op, dashboards.open())
  state.row = { ...row, bin: "another" }
  prepare.resolve("")
  await op
  const target = { bin: row.bin, pid: service.pid }
  assert.deepEqual(calls, [["prepareDashboards", target], ["openDashboards", { ...target, generation: "" }]])
  assert.deepEqual(launches, [url])
  assert.ok(!dashboards.opening())
  assert.equal(dashboards.progress(), "")
})

test("reject malformed prepare, failed open, unsafe URL and browser failure without replay", async () => {
  for (const [prepare, open, expected] of [
    [undefined, url, "dashboardsOpenFailed"], ["42", "http://example.org", "dashboardsOpenFailed"],
    ["42", Error("backend failed"), "backend failed"],
  ]) {
    const { dashboards, calls, launches } = setup({
      prepareDashboards: async () => prepare,
      openDashboards: async () => { if (open instanceof Error) throw open; return open },
    })
    await dashboards.open()
    assert.equal(calls.length, prepare ? 2 : 1)
    assert.equal(launches.length, 0)
    assert.equal(notices.at(-1), expected)
  }
  const calls = []
  const dashboard = createDashboards({
    specific: async name => { calls.push(name); return name === "openDashboards" ? url : "" },
  }, () => service, async () => ({ opened: false }))
  await dashboard.open()
  assert.equal(notices.at(-1), "dashboardsBrowserOpenFailed")
  assert.deepEqual(calls, ["prepareDashboards", "openDashboards"])
})

test("progress resets only idle timer, both hard limits and idle expiry cancel and ignore late success", async () => {
  for (const deadline of [960000, 390000, 120000]) {
    const prepare = deadline === 960000
    const stage = prepare ? "installing" : "starting"
    const delayed = Promise.withResolvers()
    const { dashboards, calls, launches } = setup({
      prepareDashboards: async () => prepare ? delayed.promise : "generation",
      openDashboards: () => delayed.promise, dashboardProgress: async () => stage, stopDashboards: async () => true,
    })
    const op = dashboards.open()
    await tick()
    const hard = prepare ? 960000 : 390000, original = timer(hard), idle = timer(120000)
    await fire(1000)
    assert.equal(dashboards.progress(), prepare ? "dashboardsInstalling" : "dashboardsStarting")
    assert.equal(timer(hard), original)
    assert.notEqual(timer(120000), idle)
    await fire(deadline)
    await op
    delayed.resolve(prepare ? "generation" : url)
    await tick()
    assert.equal(notices.at(-1), "dashboardsReadyTimeout")
    assert.equal(calls.at(-1)[0], "stopDashboards")
    assert.equal(calls.filter(([name]) => name === "stopDashboards").length, 1)
    assert.equal(launches.length, 0)
    assert.equal(timers.size, 0)
  }
})

test("expired or cancelled requests never stop a replacement dashboard", async () => {
  for (const prepare of [true, false]) {
    const deadlines = { poll: 1000, idle: 120000, limit: prepare ? 960000 : 390000 }
    for (const event of ["idle", "limit", "poll", "dispose"]) {
      const delayed = Promise.withResolvers()
      const { calls, dashboards, launches, state } = setup({
        prepareDashboards: async () => prepare ? delayed.promise : "generation",
        openDashboards: () => delayed.promise,
        stopDashboards: async () => true,
      })
      const op = dashboards.open()
      await tick()
      assert.equal(calls.at(-1)[0], prepare ? "prepareDashboards" : "openDashboards")
      if (event === "dispose") {
        dashboards.dispose()
      } else {
        // A PID can be reused, so a new generation alone must fence off cleanup.
        state.service = { ...service, generation: service.generation + 1 }
        await fire(deadlines[event])
      }
      await op
      delayed.resolve(prepare ? "late" : url)
      await tick()
      assert.equal(calls.some(([name]) => name === "stopDashboards"), false)
      assert.deepEqual(launches, [])
      assert.equal(dashboards.opening(), false)
      assert.equal(timers.size, 0)
    }
  }
})

test("replacement and disposal fence off delayed browser launches", async () => {
  for (const dispose of [false, true]) {
    const delayed = Promise.withResolvers()
    const { dashboards, launches, state } = setup({
      prepareDashboards: async () => "g", openDashboards: () => delayed.promise,
    })
    const op = dashboards.open()
    await tick()
    if (dispose) dashboards.dispose()
    else state.service = { ...service, generation: 10 }
    delayed.resolve(url)
    await op
    assert.deepEqual(launches, [])
  }
})

test("normalized path cache suppresses stale reads and duplicate writes, cancellation keeps applied change", async () => {
  assert.equal(normalizeOpenSearchPath(" /brew\\libexec// "), "/brew/libexec")
  const read = Promise.withResolvers(), change = Promise.withResolvers()
  const { state, settings, calls, binding, doc } = setup({
    fetchDevModeState: () => read.promise, applyDevMode: () => change.promise,
  })
  const pending = binding.refresh()
  const save = binding.apply(true)
  assert.ok(binding.blocked())
  await binding.apply(true)
  change.resolve(true)
  await save
  read.resolve(false)
  await pending
  assert.equal(state.loads, 1)
  assert.equal(state.prompts, 1)
  assert.ok(binding.dev())
  assert.ok(settings.bind({ ...row, installDir: "/brew//" }, doc).dev())
  assert.ok(!settings.bind({ ...row, installDir: "/different" }, doc).dev())
  assert.deepEqual(calls.map(([name]) => name), ["fetchDevModeState", "applyDevMode"])
  assert.deepEqual(notices, ["devModeRestartTip"])
  assert.ok(!settings.busy())
})

test("disable warns, preserves drafts, restarts only the captured generation, reports failures", async () => {
  for (const replaced of [false, true]) {
    const { state, binding, calls } = setup({
      applyDevMode: async () => {
        if (replaced) state.service = { ...service, generation: 41 }
        return false
      },
      restart: async () => { throw Error("restart failed") },
    })
    state.confirm = state.dirty = true
    const offset = notices.length
    await binding.apply(false)
    assert.ok(!binding.dev() && !binding.blocked())
    assert.equal(state.loads, 0)
    assert.equal(state.prompts, 1)
    const expected = ["devModeDisableAdminTip", "devModeRestartTip"]
    if (replaced) assert.equal(calls.length, 1)
    else {
      assert.deepEqual(calls[1], ["restart", { bin: row.bin, generation: 9 }])
      assert.deepEqual(state.reported, ["restart failed", undefined])
      assert.equal(state.refreshed, true)
      expected.push("restart failed")
    }
    assert.deepEqual(notices.slice(offset), expected)
  }
})

test("the developer-mode restart notice retains the failed service generation", async () => {
  const failed = { ...service, generation: 10, state: "error", error: "start failed" }
  const { state, binding } = setup({
    applyDevMode: async () => true,
    restart: async () => failed,
  })
  state.confirm = true
  await binding.apply(true)
  assert.deepEqual(notices, ["devModeRestartTip", "start failed"])
  assert.deepEqual(state.reported, ["start failed", failed])
  assert.equal(state.refreshed, true)
})

test("failed write unlocks retry and does not request restart or reload", async () => {
  const { state, binding } = setup({ applyDevMode: async () => { throw Error("conflict") } })
  await binding.apply(true)
  assert.ok(!binding.dev() && !binding.blocked())
  assert.equal(state.loads + state.prompts, 0)
  assert.deepEqual(notices, ["conflict"])
})

const result = { directory: "/certs", backup: "/backup", caCert: "/ca.crt" }
test("TLS requires stopped selection, merges duplicate submissions, protects snapshots and binds output by path", async () => {
  const write = Promise.withResolvers()
  const { state, settings, calls, binding, doc } = setup({
    configureLocalTLS: () => write.promise,
    fetchDevModeState: async () => true, openTlsDirectory: async () => true,
  })
  assert.ok(binding.tlsDisabled())
  state.service = { state: "stopped" }
  settings.caKey.set("")
  assert.ok(binding.tlsDisabled())
  settings.caKey.set("  ")
  assert.ok(!binding.tlsDisabled())
  settings.caKey.set("/custom.key")
  settings.defaults({ caCert: "", caKey: "" })
  assert.ok(!binding.tlsDisabled())
  const pending = binding.configure()
  settings.caKey.set("/changed.key")
  settings.enterConfig()
  settings.defaults({ caCert: "/next.crt", caKey: "/next.key" })
  assert.equal(settings.caCert(), "/next.crt")
  assert.equal(settings.caKey(), "/next.key")
  assert.ok(settings.busy() && binding.blocked())
  assert.equal(pending, settings.bind(row, doc).configure())
  await binding.apply(true)
  assert.deepEqual(calls, [["configureLocalTLS", { bin: row.bin, caCert: "/ca.crt", caKey: "/custom.key" }]])
  write.resolve(result)
  assert.ok(await pending)
  await tick()
  assert.ok(binding.dev() && !binding.blocked())
  assert.equal(state.loads, 1)
  assert.equal(settings.bind({ ...row, installDir: "/different" }, doc).tlsResult(), null)
  assert.equal(binding.tlsResult().backup, "/backup")
  await binding.openDirectory()
  assert.deepEqual(calls.at(-1), ["openTlsDirectory", { bin: row.bin, directory: "/certs" }])
})

test("TLS unknown outcome never replays or accepts late results, failed requests release the slot", async () => {
  const first = Promise.withResolvers()
  let attempts = 0
  const { state, settings, binding } = setup({
    configureLocalTLS: () => {
      attempts++
      if (attempts === 1) return first.promise
      if (attempts === 2) throw Error("invalid CA")
      return Promise.resolve(result)
    },
    fetchDevModeState: async () => false,
  })
  state.service = { state: "stopped" }
  state.dirty = true
  const timeout = binding.configure()
  await fire(120000)
  assert.equal(await timeout, false)
  first.resolve(result)
  await tick()
  assert.ok(!binding.tlsResult() && !settings.busy())
  assert.equal(attempts, 1)
  assert.equal(await binding.configure(), false)
  assert.ok(await binding.configure())
  assert.equal(state.loads, 0)
  assert.deepEqual(notices, ["tlsTimeout", "invalid CA", "tlsConfigured"])
})

test("HTTPS preflight and TLS errors use the original bilingual notices without losing diagnostic context", async () => {
  const backend = (code, message) => Object.assign(Error(message), { code })
  for (language of [0, 1]) {
    const { state, dashboards, binding } = setup({
      prepareDashboards: async () => { throw backend("dashboardsTlsUnsupported", "Dashboards does not support an HTTPS backend") },
      configureLocalTLS: async () => { throw backend("tlsCAInvalid", "Invalid RSA CA") },
    })
    await dashboards.open()
    assert.equal(notices.at(-1), language ? "Dashboards 暂不支持启用 TLS 的 OpenSearch 集群。" :
      "TLS secured OpenSearch clusters are not supported by Dashboards yet.")
    state.service = { state: "stopped" }
    await binding.configure()
    assert.match(notices.at(-1), language ? /CA 证书.*RSA.*未加密/ : /CA certificate.*RSA.*unencrypted/)
    const unavailable = backend("dashboardsHomebrewVersionUnavailable", "No bottle")
    assert.match(operationError(unavailable, "dashboardsOpenFailed", "3.9.0"), /3\.9\.0/)
    assert.equal(operationError(unavailable, "dashboardsOpenFailed"), "No bottle")
    const missing = backend("dashboardsBackendUnavailable", "OpenSearch returned HTTP 200 without a version number")
    assert.equal(operationError(missing, "dashboardsOpenFailed"), language
      ? "无法连接正在运行的 OpenSearch 后端（HTTP 200）。"
      : "The running OpenSearch backend could not be reached (HTTP 200).")
    const wrong = backend("dashboardsVersionMismatch", "Dashboards version 2.0.0 does not match OpenSearch version 3.9.0.")
    assert.equal(operationError(wrong, "dashboardsOpenFailed"), language
      ? "Dashboards 版本 2.0.0 与 OpenSearch 版本 3.9.0 不匹配。"
      : "Dashboards version 2.0.0 does not match OpenSearch version 3.9.0.")
    const invalidDN = backend("tlsIdentityInvalid", "plugins.security.nodes_dn must be a list of strings")
    assert.ok(operationError(invalidDN, "tlsFailed").includes(invalidDN.message))
    for (const code of ["dashboardsVersionMismatch", "dashboardsStartTimeout", "dashboardsStopPartial",
      "dashboardsBackendUnavailable", "tlsCleanup", "conflict", "unknown"]) {
      const detail = "HTTP 503, PID 099, /path/to/log\ncleanup failed"
      assert.equal(operationError(backend(code, detail), "dashboardsOpenFailed"), detail)
    }
  }
})
