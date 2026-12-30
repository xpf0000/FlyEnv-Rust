// Node 24+. Exercise the actual PHP definitions and visibility write queue without mounting JSX.
import { projectRuntimes } from "../../src/modules/PHP/ProjectRuntimes.ts"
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
      source: "export function register(php, notify, projects, platform = { os: 'macos' }, active = () => 'php', fail = () => {}, creation = undefined) {\n" + definitions }
  },
})
try {
  const { register } = await import(moduleUrl)
  const { ModuleVisibility } = await import("../../src/core/ModuleVisibility.ts")
  const events = []
  let stop, busy = false, owned = false
  const rows = [
    { bin: "/opt/sbin/php-fpm84", phpBin: "/opt/bin/php84", version: "8.4.23" },
    { bin: "/local/sbin/php-fpm", installDir: "/local/", version: "8.3.32" },
    { bin: "/disabled", phpBin: "/disabled/php", version: "8.2.0", enable: false },
    { bin: "/fpm", phpBin: "/fpm", version: "8.1.0" },
  ]
  assert.deepEqual(projectRuntimes(rows).map(row => row.bin), ["/opt/bin/php84", "/local/bin/php"])
  assert.deepEqual(projectRuntimes(rows, true).map(row => row.bin), ["/opt/bin/php84"])
  const cgi = {bin:"C:/php/php-cgi.exe",version:"8.4.1",installDir:"C:/php"}
  assert.deepEqual(projectRuntimes([cgi], true), [])
  assert.equal(projectRuntimes([{...cgi, phpBin:"C:/php/php.exe"}], true)[0].bin, "C:/php/php.exe")
  assert.equal(rows[0].bin, "/opt/sbin/php-fpm84")
  const projects = {
    initialize: async () => true, service: { disabled: () => false }, monitor: () => false, startupTargets: async () => ["site"],
    groupControl: async action => { events.push("project " + action); return true },
  }
  const [php, fpm] = register({
    typeFlag: "php", moduleType: "language",
    initialize: async () => false, monitor: () => owned,
    service: { disabled: () => busy },
    groupControl: async action => { events.push(action); return stop() },
  }, key => events.push(key), projects)
  assert.equal(await fpm.initialize(), false)
  assert.equal(await php.initialize(), true)
  assert.equal(php.service, projects.service)
  assert.notEqual(fpm.service, projects.service)
  assert.deepEqual(await php.startupTargets(), ["site"])
  assert(await php.groupControl("start"))
  assert.deepEqual(events.splice(0), ["project start"])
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
