// Exercise the real controller and archive adapter. Only the native prompt,
// signals and IPC are replaced. No host SDKs, files or network are needed.
import assert from "node:assert/strict"
import { registerHooks } from "node:module"

const stubs = {
  nsh: 'export const signal=v=>{const r=()=>v;r.set=x=>v=x;r.update=f=>v=f(v);return r}',
  "../../core/Notification": 'export const fail=e=>{throw e},notify=()=>{}',
  "../../lang": 'export const t=key=>key',
  "../ServiceManager/ManagedRemoval": 'export const managedRemoval=()=>({ask:(...args)=>globalThis.confirmRemoval(...args)})',
}
registerHooks({resolve(name, context, next) {
  if (Object.hasOwn(stubs, name)) return {url:"data:text/javascript," + encodeURIComponent(stubs[name]), shortCircuit:true}
  const source = name.endsWith("/ModuleStaticItem") || name === "./RemovalIdentity"
  return next(source ? name + ".ts" : name, context)
}})
const { managedArchiveSource } = await import("../../src/components/VersionManager/ManagedArchiveSource.ts")
const tick = () => new Promise(resolve => setImmediate(resolve))
const directory = "/tmp/app/flutter/packages/flutter-3.9.0"
const binary = { bin: directory + "/bin/flutter", installDir: directory, source: "PoC" }
const selected = { ...binary, version: "3.9.0" }
const entry = { installed:true, managed:true, version:"3.9.0", removalIdentity:"original", url:"fixture" }

function fixture(runtime) {
  const calls = [], erased = []
  let broken = false, offline = false, replacement = false
  const client = {
    catalog: async () => {
      calls.push("feed")
      if (offline) throw Error("offline")
      return [entry]
    },
    removalIdentity: async version => {
      assert.equal(version, entry.version)
      calls.push("receipt")
      return replacement ? "replaced" : entry.removalIdentity
    },
    watchDownload: () => () => {},
    uninstall: async args => {
      calls.push("uninstall")
      assert.deepEqual(args, {version:entry.version, confirmed:true, removalIdentity:"original", confirmation:"Force Delete"})
      return {removed:entry.version}
    },
  }
  const table = {
    list: {
      installations: () => broken ? [] : [selected],
      issues: () => broken ? [binary] : [],
      refreshAfterChange: async () => { calls.push("scan"); return true },
    },
    provider:{ notes:{ get: (_, item) => item.unverified ? "invalid" : "release" } },
    forgetRemoved: async (_, row) => erased.push(row),
  }
  globalThis.confirmRemoval = async (_item, note, inspect) => {
    assert.equal(note, broken ? "invalid" : "release")
    if (!await inspect()) return false
    broken = !broken
    return "Force Delete"
  }
  const { source } = managedArchiveSource("flutter", "Flutter", client, table, {
    executable:"bin/flutter", localRemoval: runtime ? client.removalIdentity : undefined,
  })
  return { source, calls, erased,
    replace: () => replacement = true, disconnect: () => offline = true,
    breakProbe: () => broken = true }
}

for (const initiallyBroken of [false, true]) {
  const run = fixture(true)
  if (initiallyBroken) run.breakProbe()
  const leave = run.source.enter()
  await tick()
  leave()
  run.source.enter()
  await tick()
  assert.deepEqual(run.calls, ["feed"], "re-entry should reuse the populated catalog")
  await run.source.refresh()
  run.disconnect()
  await run.source.uninstall(run.source.catalog()[0])
  assert.deepEqual(run.calls, ["feed", "feed", "receipt", "uninstall", "scan", "feed"])
  assert.equal(run.source.catalog()[0].installed, false)
  assert.equal(run.erased.length, 1)
  assert.equal(!!run.erased[0].unverified, initiallyBroken)
  assert.equal(run.erased[0].version, initiallyBroken ? undefined : entry.version)
  run.source.dispose()
}
const stale = fixture(true)
await stale.source.refresh()
stale.replace()
await stale.source.uninstall(stale.source.catalog()[0])
assert.deepEqual(stale.calls, ["feed", "receipt"])
assert.equal(stale.erased.length, 0)
const other = fixture(false)
await other.source.refresh()
other.source.enter()
await tick()
assert.deepEqual(other.calls, ["feed", "feed"])
console.log("PASS runtime re-entry, explicit refresh, offline identity, note changes, replaced trees and other providers")

// Only an active transfer finishing should reconcile an installation failure.
// An old error on entry and an explicit cancellation must not issue a fetch.
for (const runtime of [true, false]) {
  let receive
  const calls = []
  const item = { version:"8.0.1", url:"archive", installed:false }
  const snapshot = (state, percent) => ({state, version:item.version, percent})
  const error = { ...snapshot("error", 100), error:"bad archive" }
  const client = {
    catalog: async () => { calls.push("feed"); return [item] },
    watchDownload: callback => { receive = callback; return () => { receive = undefined } },
    download: async () => { calls.push("start"); return snapshot("downloading", null) },
    cancel: async () => snapshot("cancelled", null),
  }
  const { source } = managedArchiveSource("dotnet", ".NET", client, {
    list: { refreshAfterChange: async () => { calls.push("scan"); return true } },
  }, { refreshOnTransferEnd: runtime, onError: () => calls.push("error") })
  let leave = source.enter()
  await tick()
  receive(error)
  await tick()
  assert.deepEqual(calls.splice(0), ["feed", "error"])
  await source.download(item)
  const previous = receive
  receive(snapshot("installing", 100))
  assert(source.active() && !source.catalog()[0].installed)
  leave()
  assert.equal(receive, previous)
  receive(snapshot("downloading", null))
  receive(snapshot("downloading", 25))
  assert.equal(source.transfer().percent, 25)
  receive(error)
  previous(error)
  await tick()
  assert(!source.active() && !source.catalog()[0].installed)
  assert.deepEqual(calls.splice(0), runtime ? ["start", "error", "feed", "scan"] : ["start", "error"])
  leave = source.enter()
  await tick()
  calls.length = 0
  await source.download(item)
  previous(error)
  assert(source.active())
  await source.cancel()
  await tick()
  assert.deepEqual(calls.splice(0), ["start"])
  await source.download(item)
  receive(snapshot("installed", 100))
  await tick()
  assert.deepEqual(calls, runtime ? ["start", "feed", "scan"] : ["start", "scan", "feed"])
  leave()
  source.dispose()
}
console.log("PASS cached extraction, retry, failure reconciliation, leave, stale event, cancel and explicit restart")
