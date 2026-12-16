// Run from the repository root with Node 24. No NSH session, packages or network needed.
import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { registerHooks } from "node:module"
import { pathToFileURL } from "node:url"

const path = pathToFileURL("src/modules/Setup/Plugins/controller.ts")
const fixtures = JSON.parse(readFileSync("tests/parity/plugin-market/fixtures.json", "utf8"))
const signal = value => Object.assign(() => value, { set(next) { value = next } })
const language = signal("en")
const clock = new Map()
const calls = []
const old = Promise.withResolvers()
const obsolete = Promise.withResolvers()
const delayed = Promise.withResolvers()
let generation = 0, failToggle = false, sources = []
const official = fixtures.official.map(row => ({
  official: true, source: "https://official.invalid/feed.json", apiVersion: 1, compatible: true,
  descriptionZh: row.description?.zh, descriptionEn: row.description?.en, ...row,
}))
const third = fixtures.thirdParty.map(row => ({
  ...row, artifactUrl: "https://example.invalid/pkg", sha256: "a".repeat(64), compatible: true, official: false, apiVersion: 1, source: fixtures.source,
}))

async function request(route, args) {
  calls.push([route, args])
  switch (route) {
    case "plugins.market":
      generation++
      if (generation === 1) return old.promise
      if (generation === 3) return obsolete.promise
      return sources.length ? [...official, ...third] : official
    case "plugins.installed": return official.filter(row => row.installed)
    case "plugins.catalog": return { items: [], diagnostics: [] }
    case "plugins.sources": return sources
    case "plugins.addSource":
      assert.equal(args.url, fixtures.source)
      sources = [args.url]
      return sources
    case "plugins.removeSource":
      assert.equal(args.url, fixtures.source)
      sources = []
      return sources
    case "plugins.install": return false
    case "plugins.toggle":
      if (failToggle) throw Error("toggle failed")
      return true
    case "plugins.uninstall": return delayed.promise
    default: throw Error(route)
  }
}

// Substitute only the production controller's imports. Run the real exported controller.
globalThis.marketTest = { signal, request, language }
const mocks = new Map([
  ["nsh", "export const signal = globalThis.marketTest.signal"],
  ["../../../bridge", "export const request = globalThis.marketTest.request"],
  ["../../../lang", "export const locale = globalThis.marketTest.language"],
  ["./lang", "export const tr = key => key"],
  ["../../../store/License", "export const hasActiveLicense = async () => true"],
])
const hooks = registerHooks({
  resolve(specifier, context, next) {
    if (context.parentURL !== path.href) return next(specifier, context)
    assert(mocks.has(specifier), "Unexpected dependency " + specifier)
    return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(mocks.get(specifier)) }
  },
})
const { market, comparePluginVersions: compare, actionFor, pluginDescription } = await import(path)
hooks.deregister()
delete globalThis.marketTest
const realTimers = { setTimeout, clearTimeout }
globalThis.setTimeout = (callback, ms) => { clock.set(callback, ms); return callback }
globalThis.clearTimeout = key => clock.delete(key)
try {
  assert.equal(compare("1.0.0", "1.0.0-alpha"), 1)
  assert.equal(compare("1.10.1", "1.9.1"), 1)
  assert.equal(compare("1.0.0-alpha", "1.0.0-beta"), -1)
  assert.deepEqual(official.map(actionFor), ["Install", "Update", "Reinstall", "UpdateFlyEnv"])
  assert.equal(pluginDescription(official[0]), fixtures.official[0].description.en)
  language.set("zh-CN")
  assert.equal(pluginDescription(official[0]), fixtures.official[0].description.zh)

  const first = market.refresh()
  assert.equal(first, market.refresh())
  assert([...clock.values()].every(ms => ms === 120_000))
  await market.source(" " + fixtures.source + " ", true)
  assert.deepEqual(market.sources(), [fixtures.source])
  old.resolve([])
  await first
  assert.deepEqual(market.catalog(), [...official, ...third])
  assert.equal(market.loading(), false)
  const second = market.refresh()
  await market.source(fixtures.source, false)
  obsolete.reject(Error("obsolete"))
  await second
  assert.equal(market.error(), "")
  assert.deepEqual(market.sources(), [])
  assert.deepEqual(market.catalog(), official)
  assert.equal(market.sourceBusy(), false)

  await market.source(fixtures.source, true)
  assert.throws(() => market.install(third[0], false), /ThirdPartyInstallConfirm/)
  assert.throws(() => market.install(official[3], true), /UpdateFlyEnv/)
  market.licensed.set(false)
  assert.throws(() => market.install(official[0], true), /LicenseRequiredTips/)
  market.licensed.set(true)
  await market.install(third[0], true)
  assert.equal(market.restartRequired(), true)
  await market.install(third[1], false)
  await market.install(official[0], true)
  assert.deepEqual(calls.filter(([cmd]) => cmd === "plugins.install").map(([, args]) => args.source),
    [fixtures.source, fixtures.source, "official"])

  const confirmed = calls.find(([cmd]) => cmd === "plugins.install")[1]
  for (const field of ["apiVersion", "artifactUrl", "sha256"]) assert.equal(confirmed[field], third[0][field])

  const pending = market.toggle(official[1])
  assert.equal(pending, market.toggle(official[1]))
  assert(market.busyById().has(official[1].id))
  await pending
  assert.equal(calls.filter(([cmd]) => cmd === "plugins.toggle").length, 1)
  assert.equal(market.restartRequired(), false)
  assert.equal(market.busyById().size, 0)
  failToggle = true
  await assert.rejects(market.toggle(official[1]), /toggle failed/)
  assert.equal(market.busyById().size, 0)
  const slow = market.uninstall(official[2])
  assert.equal(clock.size, 1)
  for (const [timer, ms] of clock) {
    assert.equal(ms, 600_000)
    clock.delete(timer)
    timer()
  }
  await assert.rejects(slow, /Timeout/)
  assert.equal(market.busyById().size, 0)
  const count = calls.length
  delayed.resolve(false)
  await new Promise(resolve => setImmediate(resolve))
  assert.equal(market.restartRequired(), false)
  assert.equal(calls.length, count)
  console.log("PASS plugin market controller fixtures", calls.length, "mock requests")
} finally {
  Object.assign(globalThis, realTimers)
}
