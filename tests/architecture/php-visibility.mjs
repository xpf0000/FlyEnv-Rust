// Node 24+. Exercise the actual PHP definitions and visibility write queue without mounting JSX.
import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { registerHooks } from "node:module"
import { setImmediate as flush } from "node:timers/promises"

const moduleUrl = new URL("../../src/modules/PHP/Module.tsx", import.meta.url)
const file = readFileSync(moduleUrl, "utf8")
const definitions = file.slice(file.indexOf("  const phpFpm ="))
assert(definitions.includes("return ["))
const hooks = registerHooks({
  resolve(id, context, next) {
    if (id === "nsh") {
      const source = `export function signal(value) {
        const read = () => value
        read.set = next => { value = next }
        read.update = fn => read.set(fn(value))
        return read
      }`
      return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(source) }
    }
    return next(id, context)
  },
  load(id, context, next) {
    if (id !== moduleUrl.href) return next(id, context)
    return { shortCircuit: true, format: "module-typescript",
      source: "export function register(php, notify) {\n" + definitions }
  },
})
try {
  const { register } = await import(moduleUrl)
  const { ModuleVisibility } = await import("../../src/core/ModuleVisibility.ts")
  const events = []
  let stop, busy = false, owned = false
  const [php, fpm] = register({
    typeFlag: "php", moduleType: "language",
    monitor: () => owned,
    service: { disabled: () => busy },
    groupControl: async action => { events.push(action); return stop() },
  }, key => events.push(key))
  const store = new ModuleVisibility({
    get: id => [php, fpm].find(item => item.typeFlag === id),
    applyVisibility() {},
  }, {
    async write(ids, visible) {
      events.push([ids, visible])
      return ids.map(module => ({ module, visible }))
    },
  })
  store.state.set("ready")
  assert(await store.set([fpm], false))
  owned = true
  assert(await store.set([fpm], true))
  assert(await store.set([php], false))
  assert.deepEqual(events.splice(0), [[["php-fpm"], false], [["php-fpm"], true], [["php"], false]])
  busy = true
  assert.equal(await store.set([fpm], false), false)
  assert.deepEqual(events.splice(0), ["busy"])
  busy = false
  stop = () => false
  assert.equal(await store.set([fpm], false), false)
  assert.deepEqual(events.splice(0), ["stop"])
  stop = () => true // A different row started while the first stop was in flight.
  assert.equal(await store.set([fpm], false), false)
  assert.deepEqual(events.splice(0), ["stop"])
  const deferred = Promise.withResolvers()
  stop = () => deferred.promise
  const hiding = store.set([php, fpm], false)
  await flush()
  assert.deepEqual(events, ["stop"])
  assert.equal(await store.set([fpm], false), false)
  owned = false
  deferred.resolve(true)
  assert(await hiding)
  assert.deepEqual(events, ["stop", [["php", "php-fpm"], false]])
  console.log("PASS PHP visibility keeps CLI independent and waits for the whole FPM group")
} finally {
  hooks.deregister()
}
