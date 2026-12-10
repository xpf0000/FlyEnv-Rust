// Headless test of the production owner and package controllers with controlled transport.
const assert = require("node:assert/strict")
const Module = require("node:module")
const fs = require("node:fs")
const path = require("node:path")
const ts = require("typescript")
const load = Module._load
function signal(value) {
  const state = () => value
  state.set = (next) => {
    value = next
  }
  state.update = (change) => {
    value = change(value)
  }
  return state
}
Module._load = function (name, ...args) {
  if (name === "nsh") return { signal }
  if (name === "flyenv-native") return {}
  if (name.endsWith("/lang/index")) return { t: (x) => x }
  return load.call(this, name, ...args)
}
require.extensions[".ts"] = (module, file) =>
  module._compile(
    ts.transpileModule(fs.readFileSync(file, "utf8"), {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    file,
  )
const { TerminalSessions } = require(path.resolve("src/components/Terminal/Sessions.ts"))
const { HomebrewController } = require(
  path.resolve("src/components/VersionManager/brew/Controller.ts"),
)
const size = { cols: 80, rows: 24, resumeOnly: false }
const delay = () => new Promise((done) => setTimeout(done, 0))
async function verify() {
  const sessions = new TerminalSessions(() => {})
  const events = []
  let opens = 0,
    release
  const alpha = {
    namespace: "alpha",
    key: "same",
    title: () => "alpha",
    observeWhileHidden: true,
    open: async () => {
      opens++
      await new Promise((done) => {
        release = done
      })
      return { id: 1 }
    },
    channel: { read: async () => ({ code: 7 }) },
    onExit: (code) => events.push(["alpha", code]),
  }
  const beta = {
    ...alpha,
    namespace: "beta",
    open: async () => ({ id: 1 }),
    onExit: (code) => events.push(["beta", code]),
  }
  sessions.show(alpha)
  const first = sessions.current().target.open(size)
  sessions.hide()
  sessions.show(alpha)
  const repeat = sessions.current().target.open(size)
  sessions.show(beta)
  const currentBeta = sessions.current().target
  await currentBeta.open(size)
  assert.equal(opens, 1, "concurrent open of one identity")
  release()
  await Promise.all([first, repeat])
  assert.equal(sessions.known().length, 2, "both modules keep same business key and handle")
  sessions.tick()
  await delay()
  assert.deepEqual(events, [["alpha", 7]])
  sessions.ended(currentBeta, 1)
  sessions.show(beta)
  const replacement = sessions.current().target
  await replacement.open(size)
  sessions.exited(currentBeta, 1, 2)
  sessions.ended(currentBeta, 1)
  assert.equal(sessions.known().length, 2)
  sessions.exited(replacement, 1, 0)
  assert.deepEqual(events, [
    ["alpha", 7],
    ["beta", 0],
  ])
  let starts = 0,
    confirms = 0,
    closes = 0,
    refresh = 0
  const results = []
  const controller = new HomebrewController({
    sessions,
    request: (action) => ({
      namespace: "pkg",
      key: action,
      title: () => action,
      open: async () => ({ id: ++starts }),
      channel: {
        close: async () => {
          closes++
          return { code: 0 }
        },
        read: async () => ({ code: 0 }),
      },
    }),
    confirm: async () => {
      confirms++
      return true
    },
    refresh: [
      {
        name: "scan",
        run: async () => {
          refresh++
          return false
        },
      },
    ],
    complete: (r) => results.push(r),
    busy: () => {},
  })
  await controller.run("install")
  sessions.hide()
  sessions.tick()
  await delay()
  assert.equal(results[0].outcome, "partial")
  const beforeRetry = sessions.known().find((s) => s.target.namespace === "pkg")
  sessions.show(beforeRetry.target, true)
  assert.equal(starts, 1, "viewing completed output cannot replay")
  await Promise.all([controller.run("install"), controller.run("install")])
  assert.deepEqual([starts, confirms, closes, refresh], [2, 2, 1, 1])
  sessions.exited(beforeRetry.target, beforeRetry.id, 0)
  assert.equal(results.length, 1)
  console.log(
    "PASS same identity open coalesced, late hidden receipt, same key/handle owners, stale exit/end, view versus confirmed retry, partial refresh",
  )
}
verify().catch((e) => {
  console.error(e)
  process.exitCode = 1
})
