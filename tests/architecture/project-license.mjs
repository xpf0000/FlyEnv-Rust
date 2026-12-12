// Run from repo root with node --experimental-transform-types (tested on Node 24). Only the project callbacks are run; no native bridge or real keys.
import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { registerHooks } from "node:module"
import { resolve } from "node:path"
import { pathToFileURL } from "node:url"
import { setImmediate as flush } from "node:timers/promises"

const url = (path) => pathToFileURL(resolve("src", path)).href
const projects = url("components/LanguageProjects/Projects.tsx")
const store = url("components/LanguageProjects/ProjectStore.ts")
const license = url("store/License.ts")
const imports = { "./ProjectStore": store, "../../store/License": license }
const stubs = {
  nsh: "export const {signal,computed,effect,cleanup}=globalThis.projectTest",
  "flyenv-native": "export const FlyEnv={}",
  "../bridge": "export const request=(...args)=>globalThis.projectTest.request(...args)",
  "../../core/Notification": "export const fail=e=>globalThis.projectTest.errors.push(e.message)",
}
let cleanup = [], reads = 0, signalWrites = 0
let status
const errors = []
function signal(value) {
  const read = () => value
  read.set = (next) => { value = next; signalWrites++ }
  return read
}
globalThis.projectTest = {
  errors, signal, computed: fn => fn,
  effect(fn) { const dispose = fn(); if (dispose) cleanup.push(dispose) },
  cleanup(fn) { cleanup.push(fn) },
  request(route) {
    assert.equal(route, "settings.licenseStatus")
    reads++
    return status()
  },
}
const hooks = registerHooks({
  resolve(specifier, context, next) {
    if ([projects, store, license].includes(context.parentURL)) {
      if (Object.hasOwn(imports, specifier)) return { url: imports[specifier], shortCircuit: true }
      if (Object.hasOwn(stubs, specifier))
        return { url: "data:text/javascript," + encodeURIComponent(stubs[specifier]), shortCircuit: true }
    }
    return next(specifier, context)
  },
  load(id, context, next) {
    if (id !== projects) return next(id, context)
    const source = readFileSync(new URL(id), "utf8")
    // Expose the real component callbacks without JSX. Model each mount and disposal explicitly.
    const start = source.indexOf("export function Projects(")
    const end = source.indexOf("\n  return (\n    <View", start)
    assert(start > 0 && end > start)
    return { format: "module-typescript", shortCircuit: true, source: `
import { signal, computed, effect, cleanup } from "nsh"
import { hasActiveLicense } from "../../store/License"
import { newProject } from "./ProjectStore"
import { fail } from "../../core/Notification"
${source.slice(start, end)}
  return { search, items, edit, draft, locked, licensed, close }
}` }
  },
})
try {
  const { Projects } = await import(projects)
  const { ProjectStore, newProject } = await import(store)
  let routes = 0
  const mount = (count, responder) => {
    status = responder
    const items = Array.from({ length: count }, (_, i) =>
      ({ ...newProject(), id: String(i), comment: "row " + i, isService: i % 2 === 0 }))
    const snapshot = { items, revision: "saved" }
    const storage = new ProjectStore({ read: async () => structuredClone(snapshot), save: async () => { throw Error("license revoked") } }, () => true)
    storage.snapshot.set(snapshot)
    const callbacks = Projects({store:storage, openLicense:()=>routes++, dirty:()=>{}, scan:()=>{}, runs:{refresh(){}}})
    return { ...callbacks, snapshot, storage, leave() { cleanup.splice(0).forEach(fn => fn()) } }
  }
  const below = mount(2, () => { throw Error("unexpected read") })
  below.edit()
  assert.equal(reads, 0)
  assert.equal(below.draft().project.id, "")
  below.leave()
  for (const result of ["inactive", "invalid", "identityUnavailable", "error"]) {
    const page = mount(3, () => { if (result === "error") throw Error("read failed"); return result })
    const before = routes
    page.edit()
    assert.equal(page.draft(), undefined)
    assert.equal(routes, before)
    await flush()
    page.search.set("row 1")
    assert.equal(page.items().length, 1)
    assert(page.locked())
    page.search.set("no result")
    assert.equal(page.items().length, 0)
    page.edit()
    assert.equal(routes, before + 1)
    assert.equal(page.draft(), undefined)
    page.edit(page.snapshot.items[1])
    assert.equal(page.draft().project.id, "1")
    page.leave()
  }
  assert.deepEqual(errors, ["read failed"])
  for (const reload of [false, true]) {
    const authorized = mount(3, () => "active")
    await flush()
    assert(!authorized.locked())
    authorized.edit()
    const draft = authorized.draft()
    assert.equal(draft.project.id, "")
    assert.equal(await authorized.storage.save(draft.revision, draft.project), false)
    assert.equal(authorized.storage.error(), "license revoked")
    assert.equal(authorized.storage.snapshot(), authorized.snapshot)
    assert.equal(authorized.draft(), draft)
    status = () => "inactive"
    if (reload) assert(await authorized.storage.load(true))
    authorized.close()
    authorized.edit()
    assert.equal(authorized.draft(), undefined)
    await flush()
    assert(authorized.locked())
    const before = routes
    authorized.edit()
    assert.equal(routes, before + 1)
    authorized.leave()
  }
  for (const late of ["resolve", "reject"]) {
    const reply = Promise.withResolvers()
    const old = mount(4, () => reply.promise)
    old.leave()
    const current = mount(4, () => "inactive")
    await flush()
    const before = signalWrites
    reply[late](late === "resolve" ? "active" : Error("late"))
    await flush()
    assert.equal(signalWrites, before)
    assert(current.locked())
    current.leave()
  }
  assert.deepEqual(errors, ["read failed"])
  assert.equal(reads, 12)
  console.log("PASS full count, pending, active/inactive remount, errors, edit, draft preservation and late results")
} finally {
  hooks.deregister()
  delete globalThis.projectTest
}
