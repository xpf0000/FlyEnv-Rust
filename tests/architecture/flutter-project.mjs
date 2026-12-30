import assert from "node:assert/strict"
import { registerHooks } from "node:module"

// Production project controller, with deterministic replies at the module boundary.
const modules = {
  nsh: 'export const computed = f => f, signal = x => Object.assign(() => x, {set: y => x = y, update: f => x = f(x)}), cleanup = f => globalThis.dispose = f, untracked = f => f(), platform = {os:"macos"}',
  "flyenv-native": "export const FlyEnv = {}",
  "../../components/LanguageProjects/ProjectStore": "export const newProject = () => ({})",
  "../../components/LanguageProjects/Environment": "export const saveEnvironment = () => {}",
  "../../core/Notification": "export const notify = () => {}",
  "./ProjectMessages": "export const projectLabel = key => key",
}
registerHooks({ resolve(specifier, context, next) {
  if (Object.hasOwn(modules, specifier))
    return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(modules[specifier]) }
  return next(specifier, context)
} })
const { signal } = await import("nsh")
const { projectState } = await import("../../src/modules/Flutter/ProjectState.ts")
const turn = () => new Promise(resolve => setImmediate(resolve))
const original = { id: "old", path: "/project", comment: "keep", binBin: "/saved/bin/flutter", binPath: "/saved", binVersion: "1" }
const selected = { bin: "/new/bin/flutter", installDir: "/new", version: "2" }
const calls = [], writes = [], searches = [], versions = []
let revision = "config", closed = 0
const store = {
  snapshot: () => ({ revision: "snapshot", items: [original] }),
  async save(...args) { writes.push(args); return true },
  busy: () => false,
}
const ctx = {
  async scan() {}, installations: () => [selected], current: () => true, pending: signal(false), dirty: signal(false),
  client: { async specific(op, args) {
    calls.push([op, args])
    if (op === "readProjectConfig") return { revision, projectName: "project", orgName: "com.example", packageNames: {}, dependencies: [], outdated: [] }
    if (op === "applyProjectConfig") return { output: "", logs: [], outdated: [], warnings: [] }
    if (op === "pubDevSearch") return searches.shift().promise
    if (op === "pubPackageVersions") return versions.shift().promise
    throw Error(op)
  } },
}
async function open() {
  const drawer = projectState(ctx, store, "old", () => closed++)
  await turn()
  assert.equal(drawer.bin(), "")
  assert.equal(JSON.parse(drawer.json()).flutterBin, "")
  assert.deepEqual(calls.at(-1), ["readProjectConfig", { projectDir: "/project", checkOutdated: true, flutterBin: "" }])
  return drawer
}
let drawer = await open()
drawer.bin.set(selected.bin)
await drawer.load()
assert.equal(calls.at(-1)[1].flutterBin, "")
assert.equal(drawer.bin(), selected.bin)
assert.equal(JSON.parse(drawer.json()).flutterBin, selected.bin)
revision = "foreign"
await drawer.load()
assert.equal(drawer.error(), "stale")
assert.equal(drawer.revision(), "config")
globalThis.dispose()
await drawer.submit()
assert.deepEqual(writes, [])
revision = "config"
for (const bin of [selected.bin, ""]) {
  drawer = await open()
  drawer.bin.set(bin)
  await drawer.submit()
  assert.equal(calls.at(-1)[0], "applyProjectConfig")
  assert.equal(calls.at(-1)[1].flutterBin, bin)
  assert.deepEqual(writes.at(-1), ["snapshot", { ...original, binBin: bin,
    binPath: bin ? "/new" : "", binVersion: bin ? "2" : "" }, true])
  globalThis.dispose()
}
assert.equal(closed, 2)
drawer = await open()
drawer.query.set("  ")
await drawer.search()
assert.equal(calls.at(-1)[0], "readProjectConfig")
const stale = Promise.withResolvers(), fresh = Promise.withResolvers()
searches.push(stale, fresh)
drawer.query.set("test")
const first = drawer.search()
drawer.query.set("http")
stale.resolve({ results: [{ name: "stale" }] })
await first
assert.deepEqual(drawer.results(), [])
const pkg = { name: "http", latest: "" }
fresh.resolve({ results: [pkg] })
await drawer.search()
assert.deepEqual(drawer.results(), [pkg])
const normal = Promise.withResolvers(), dev = Promise.withResolvers()
versions.push(normal, dev)
const a = drawer.include(pkg, false), b = drawer.include(pkg, true)
await drawer.include(pkg, true)
assert.deepEqual(drawer.dependencies().map(d => [d.name, d.version, d.isDev]), [["http", "any", false], ["http", "any", true]])
drawer.remove(drawer.dependencies()[0].id)
normal.resolve({ versions: ["unwanted"] })
dev.resolve({ versions: ["3", "2"] })
await Promise.all([a, b])
assert.deepEqual(drawer.dependencies().map(d => d.versions), [["3", "2"]])
const late = Promise.withResolvers()
searches.push(late)
const last = drawer.search()
globalThis.dispose()
late.resolve({ results: [] })
await last
assert.deepEqual(drawer.results(), [pkg])
console.log("PASS Flutter edit, default and chosen SDK, cancel, stale config, pub search ownership and independent dev rows")
