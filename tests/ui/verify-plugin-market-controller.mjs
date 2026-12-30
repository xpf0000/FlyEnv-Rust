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
const localReads = []
const marketReads = []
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
      if (marketReads.length) return marketReads.shift().promise
      generation++
      if (generation === 1) return old.promise
      if (generation === 3) return obsolete.promise
      return sources.length ? [...official, ...third] : official
    case "plugins.installed": return official.filter(row => row.installed)
    case "plugins.catalog": return localReads.shift()?.promise ?? { items: [], diagnostics: [] }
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
const { market, createPluginMarket, comparePluginVersions: compare, actionFor, pluginDescription } = await import(path)
hooks.deregister()
delete globalThis.marketTest
const realTimers = { setTimeout, clearTimeout }
const tick = () => new Promise(resolve => setImmediate(resolve))
const scan = () => {
  const pending = Promise.withResolvers()
  localReads.push(pending)
  return pending
}
const expireReads = async () => {
  await tick()
  for (const [timer, ms] of clock) {
    assert.equal(ms, 120_000)
    clock.delete(timer)
    timer()
  }
  await tick()
}

async function desktopStartup() {
  const enabled = { items: [{ id: "opensearch", executable: true }], diagnostics: [] }
  const disabled = { items: [], diagnostics: [] }
  const start = calls.length
  const owner = createPluginMarket(), seen = []
  const first = scan()
  owner.observeLocal(value => seen.push(value))
  await expireReads()
  assert.equal(owner.loading(), false)
  assert.deepEqual(seen, [])
  first.resolve(enabled)
  await tick()
  assert.deepEqual(seen, [enabled], "initial authorization can take longer than a market query")
  assert.equal(owner.report(), enabled)
  assert.deepEqual(calls.slice(start).map(([route]) => route), ["plugins.catalog"])

  const rejected = createPluginMarket(), unauthorized = scan()
  rejected.observeLocal(value => seen.push(value))
  await expireReads()
  unauthorized.reject(Error("unavailable"))
  await tick()
  assert.deepEqual(seen, [enabled])
  assert.deepEqual(rejected.report(), disabled)
  assert.equal(calls.length, start + 2, "a denied scan must not retry")

  // Opening the market while macOS is still asking transfers startup to
  // the newest local scan. The market deadline still ends its own UI work.
  const overlapping = createPluginMarket(), visible = []
  const startup = scan()
  overlapping.observeLocal(value => visible.push(value))
  const oldRead = scan(), previous = overlapping.refresh()
  startup.resolve(disabled)
  await tick() // The retired startup's finally must leave the next scan in charge.
  const latest = scan(), current = overlapping.refresh(true)
  oldRead.resolve(disabled)
  await previous
  assert.equal(overlapping.loading(), true)
  assert.deepEqual(visible, [])
  await expireReads()
  await current
  assert.equal(overlapping.loading(), false)
  assert.equal(overlapping.error(), "Timeout")
  const before = overlapping.report()
  latest.resolve(enabled)
  await tick()
  assert.deepEqual(visible, [enabled])
  assert.equal(overlapping.report(), before)
  assert.equal(overlapping.error(), "Timeout")
  const expired = scan(), later = overlapping.refresh()
  await expireReads()
  await later
  expired.resolve(disabled)
  await tick()
  assert.deepEqual(visible, [enabled], "later market timeouts must discard late responses")
  assert.equal(overlapping.report(), before)

  for (const denied of [true, false]) {
    const next = createPluginMarket(), delivered = []
    const removed = scan()
    next.observeLocal(() => delivered.push("retired listener"))
    const stale = scan()
    next.observeLocal(value => delivered.push(value))
    removed.resolve(enabled)
    await tick()
    const response = scan(), refresh = next.refresh()
    if (denied) response.reject(Error("denied"))
    else response.resolve(disabled)
    await refresh
    stale.resolve(enabled)
    await tick()
    assert.deepEqual(delivered, denied ? [] : [disabled])
    assert.equal(next.error(), denied ? "denied" : "")
    if (!denied) assert.equal(next.report(), disabled)
  }
  // An ordinary market read may have started before a desktop listener
  // existed, or while the previous desktop was still registered.
  for (const registered of [false, true]) {
    for (const fails of [false, true]) {
      const next = createPluginMarket(), delivered = []
      const listener = value => delivered.push(value)
      if (registered) {
        const initial = scan()
        next.observeLocal(listener)
        initial.resolve(enabled)
        await tick()
        assert.deepEqual(delivered.splice(0), [enabled])
      }
      const previous = scan(), refresh = next.refresh()
      const replacement = scan()
      next.observeLocal(listener)
      replacement.resolve(disabled)
      await tick()
      if (fails) previous.reject(Error("retired"))
      else previous.resolve(enabled)
      await refresh
      assert.deepEqual(delivered, [disabled])
      assert.equal(next.report(), disabled)
      assert.equal(next.loading(), false)
      assert.equal(next.error(), "")
    }
  }

  const again = createPluginMarket(), responses = []
  const same = value => responses.push(value)
  const firstRead = scan()
  again.observeLocal(same)
  const middle = scan()
  again.observeLocal(() => responses.push("retired"))
  const last = scan()
  again.observeLocal(same)
  last.resolve(disabled)
  await tick()
  firstRead.resolve(enabled)
  middle.resolve(enabled)
  await tick()
  assert.deepEqual(responses, [disabled])
  assert.equal(again.report(), disabled)

  // A retired local failure may already be waiting in the batch when
  // another market source is still pending.
  for (const fails of [false, true]) {
    const next = createPluginMarket()
    const remote = Promise.withResolvers()
    marketReads.push(remote)
    const older = scan(), refresh = next.refresh()
    older.reject(Error("retired"))
    await tick()
    assert.equal(next.loading(), true)
    const fresh = scan()
    next.observeLocal(() => {})
    fresh.resolve(enabled)
    await tick()
    if (fails) remote.reject(Error("remote"))
    else remote.resolve(official)
    await refresh
    assert.equal(next.report(), enabled)
    assert.equal(next.loading(), false)
    assert.equal(next.error(), fails ? "remote" : "")
  }
  assert.equal(clock.size, 0)
  assert.equal(localReads.length, 0)
  assert.equal(marketReads.length, 0)
  console.log("PASS delayed desktop authorization, overlapping refresh, replacement, rejection and timeouts")
}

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
  // A timeout releases the observer, not the in-flight native uninstall.
  assert(market.busyById().has(official[2].id))
  const count = calls.length
  await assert.rejects(market.uninstall(official[2]), /Changed/)
  assert.equal(calls.length, count)
  delayed.resolve(false)
  await tick()
  assert.equal(market.busyById().size, 0)
  assert.equal(market.restartRequired(), true)
  assert.deepEqual(calls.slice(count).map(([route]) => route),
    ["plugins.market", "plugins.installed", "plugins.sources", "plugins.catalog"])
  console.log("PASS plugin market controller fixtures", calls.length, "mock requests")
  await desktopStartup()
} finally {
  Object.assign(globalThis, realTimers)
}
