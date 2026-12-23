// Exercise the real Nginx store against controlled preference and scan completions.
import assert from "node:assert/strict"
import { registerHooks } from "node:module"
import { setImmediate as settle } from "node:timers/promises"

const stubs = {
  nsh: "export const signal=v=>{const f=()=>v;f.set=x=>v=x;f.update=g=>v=g(v);return f}",
  "../../lang": "export const t=k=>k",
  "../../bridge": "export class BackendError extends Error {}; export const request=globalThis.fixture.request",
  "./Api": "export const nginx=globalThis.fixture.nginx",
  "../../core/Notification": "export const notify=()=>{}, fail=e=>globalThis.fixture.errors.push(e.message)",
  "../../core/Module/VersionPreferences": "export const checkScanDirectories=()=>{}",
}
registerHooks({
  resolve(id, ctx, next) {
    if (Object.hasOwn(stubs, id)) return {
      url: "data:text/javascript," + encodeURIComponent(stubs[id]), shortCircuit: true,
    }
    return next(id === "../../core/Module/ModuleInstalledItem" || id === "./ConfigRestarts" ? id + ".ts" : id, ctx)
  },
})
const first = { bin: "/a/nginx", installDir: "/a", version: "1.28" }
const second = { bin: "/b/nginx", installDir: "/b", version: "1.27" }
let read = async () => []
let disk = { dirs: [], notes: {}, selected: "/missing" }
const saved = []
const errors = []
globalThis.fixture = {
  errors, nginx: { scanReport: () => read(), specific: async (name) => { assert.equal(name, "versionProfile"); return disk } },
  async request(method, payload) {
    if (method === "nginxPreferences.get") return disk
    assert.equal(method, "nginxPreferences.saveChecked")
    assert.deepEqual(payload.expected, disk)
    saved.push(payload.value)
    return disk = payload.value
  },
}
const store = await import("../../src/modules/Nginx/Store.ts")
assert.equal(await store.loadProfile(), true)
await settle()
assert.deepEqual(saved, [])
read = async () => { throw new Error("scan interrupted") }
assert.equal(await store.scan(), false)
assert.deepEqual(errors, ["scan interrupted"])
assert.deepEqual(saved, [])

let pending = Promise.withResolvers()
read = () => pending.promise
const obsolete = store.scan()
await settle()
store.invalidateInstalled()
pending.resolve([first])
assert.equal(await obsolete, false)
assert.deepEqual(saved, [])

pending = Promise.withResolvers()
const scanning = store.loadProfile()
await settle()
store.selectVersion(second.bin)
await settle()
pending.resolve([first, second])
assert.equal(await scanning, true)
assert.equal(store.selected(), second.bin)
assert.deepEqual(saved.map(row => row.selected), [second.bin])

read = async () => [first]
disk = { ...disk, selected: "/another-window" }
assert.equal(await store.scan(), true)
await settle()
assert.equal(disk.selected, "/another-window")
assert.equal(saved.length, 1)
assert.deepEqual(errors, ["scan interrupted"])
console.log("Empty, failed, expired and competing Nginx scans preserve preferences")
