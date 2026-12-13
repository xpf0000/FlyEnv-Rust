import assert from "node:assert/strict"
import { registerHooks } from "node:module"
import { setImmediate as flush } from "node:timers/promises"

registerHooks({ resolve(name, context, next) {
  if (name === "nsh") return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(
    "export function signal(v) { const read = () => v; read.set = next => { v = next }; return read }") }
  return next(name, context)
}})
const { ExtensionLists } = await import("../../src/modules/PHP/ExtensionLists.ts")
const requests = [], folders = []
const push = calls => bin => new Promise((resolve, reject) => calls.push({ bin, resolve, reject }))
const queries = []
let source = "brew", tapped = false
const service = new ExtensionLists(push(requests), push(folders), async (bin, list) => {
  queries.push([bin, list])
  return { source, rows: [{ soname: "xdebug.so" }], missingTap: list && !tapped ? "shivammathur/extensions" : "" }
})
const a = service.row("/a/8.4/sbin/php-fpm")
const b = service.row("/b/8.4/sbin/php-fpm")
const pending = a.load()
await flush()
assert.equal(service.row("/a/8.4/sbin/php-fpm"), a)
assert.equal(a.load(), pending)
assert.equal(requests.length, 1)
assert.equal(folders.length, 1)
folders[0].reject(Error("no php-config"))
requests[0].resolve(["curl", "pdo", "zend opcache"])
await pending
assert.deepEqual(a.names.value(), ["curl", "pdo", "zend opcache"])
assert.equal(a.folder.error(), "no php-config")
await a.load()
assert.equal(requests.length, 1)
assert.equal(folders.length, 2)
folders.pop().resolve({ path: "/a/ext", files: ["xdebug.so"] })
await flush()
assert.deepEqual(queries, [["/a/8.4/sbin/php-fpm", false]])
assert.equal(a.source.value(), "brew")
assert.equal(a.offerTap(), false)
await Promise.all([a.loadPackages(), a.loadPackages()])
assert.equal(a.offerTap(), true)
assert.equal(a.offerTap(), false)
tapped = true
await a.loadPackages()
assert.equal(a.packages.value().missingTap, "")
await a.loadPackages()
assert.equal(queries.length, 3)
assert.equal(a.rows()[0].status, true)
assert.equal(queries[1][1], true)
const next = a.load(true)
const other = b.load()
await flush()
a.load(true)
a.load(true)
assert.equal(requests.length, 3)
assert.equal(requests[2].bin, "/b/8.4/sbin/php-fpm")
requests[2].resolve(["date"])
folders[2].resolve({ path: "/b/ext", files: [] })
await other
requests[1].resolve(["old"])
folders[1].reject(Error("stale"))
await flush()
assert.equal(requests.length, 4)
assert.equal(folders.length, 4)
assert.equal(a.names.busy(), true)
assert.equal(a.names.value()[0], "curl")
requests[3].reject(Error("read failed"))
folders[3].resolve({ path: "/a/ext", files: ["xdebug.so"] })
await next
assert.equal(a.names.value()[0], "curl")
assert.equal(a.names.error(), "read failed")
assert.equal(a.folder.value().path, "/a/ext")
assert.equal(a.names.busy(), false)
assert.deepEqual(b.names.value(), ["date"])
const retry = a.load(true)
await flush()
requests[4].resolve(["recovered"])
folders[4].reject(Error("php-config gone"))
await retry
assert.equal(a.names.error(), "")
assert.deepEqual(a.names.value(), ["recovered"])
assert.equal(a.folder.value(), undefined)
assert.equal(a.rows()[0].status, false)
assert.equal(a.folder.error(), "php-config gone")
await a.load()
assert.equal(requests.length, 5)
assert.equal(folders.length, 6)
folders[5].resolve({ path: "/a/back", files: ["xdebug.so"] })
await flush()
assert.equal(a.folder.value().path, "/a/back")
assert.equal(a.folder.error(), "")
assert.equal(a.rows()[0].status, true)
source = "port"
await a.source.load(true)
assert.equal(a.packages.value(), undefined)
await a.loadPackages()
assert.equal(a.packages.value().source, "port")
const last = a.load(true)
await flush()
service.dispose()
requests[5].resolve(["late"])
folders[6].resolve({ path: "/a/stale", files: ["xdebug.so"] })
await last
assert.deepEqual(a.names.value(), ["recovered"])
console.log("PASS PHP per-bin snapshots, in-flight refresh, partial failure, retry and disposal")

const { directive, xdebugTemplate } = await import("../../src/modules/PHP/ExtensionConfig.ts")
const xdebug = { name: "xdebug", zend: true, soname: "xdebug.so" }
assert.equal(directive(xdebug), "zend_extension=xdebug.so")
assert.equal(directive({ zend: false, soname: "http.so" }), "extension=http.so")
assert.throws(() => xdebugTemplate({ ...xdebug, soname: "http.so" }, "/tmp"))
const template = xdebugTemplate(xdebug, "/test root/php/xdebug")
assert.ok(template.startsWith('zend_extension = "xdebug.so"\n;[FlyEnv-xdebug-ini-begin]\n[xdebug]\n'))
assert.ok(template.includes("xdebug.client_port = 9003\n"))
assert.ok(template.endsWith('xdebug.output_dir = "/test root/php/xdebug"\n;[FlyEnv-xdebug-ini-end]'))

const stale = []
const replaced = new ExtensionLists(async () => ["core"], async () => ({ path: "/path", files: [] }),
  async (_, list) => list ? push(stale)(source) : { source })
const sw = replaced.row("/php")
await sw.source.load(false)
const pendingPort = sw.loadPackages()
await flush()
source = "brew"
await sw.source.load(true)
stale[0].resolve({ source: "port", rows: [xdebug] })
assert.equal(await pendingPort, false)
assert.deepEqual(sw.rows(), [])
assert.equal(sw.packages.error(), "")
replaced.dispose()
console.log("PASS PHP package source switch during a query and Xdebug directives")

const directories = []
let catalogReads = 0
const slow = new ExtensionLists(async () => ["core"], push(directories), async (_, list) => {
  if (list) catalogReads++
  return { source: "brew", rows: [xdebug] }
})
const session = slow.row("/php")
await session.open()
directories[0].resolve({ path: "/shared", files: ["xdebug.so"] })
await session.loadPackages()
assert.equal(session.rows()[0].status, true)
let settled = false
const reload = session.loadPackages(true).then(() => { settled = true })
await flush()
assert.equal(session.packageBusy(), true)
assert.equal(settled, false)
directories[1].resolve({ path: "/shared", files: [] })
await reload
assert.equal(session.packageBusy(), false)
assert.equal(session.rows()[0].status, false)
await session.open()
const reopened = session.loadPackages()
directories[2].resolve({ path: "/shared", files: ["xdebug.so"] })
await reopened
assert.equal(catalogReads, 2)
assert.equal(session.rows()[0].status, true)
slow.dispose()
console.log("PASS PHP slow directory refresh, files rechecked on reopen without a package query")

let failFiles = true
const ports = new ExtensionLists(async () => ["core"], async () => {
  if (failFiles) throw Error("cannot refresh extension directory")
  return { path: "/port", files: ["xdebug.so"], revision: "new" }
}, async () => ({ source: "port", rows: [xdebug] }))
const port = ports.row("/port/sbin/php-fpm84")
await port.open()
await port.source.load(false)
assert.equal(await port.loadPackages(true),false)
assert.equal(port.packages.value().rows[0],xdebug)
assert.match(port.folder.error(),/extension directory/)
failFiles = false
assert.equal(await port.loadPackages(true),true)
assert.equal(port.rows()[0].status,true)
ports.dispose()
console.log("PASS MacPorts directory failure is distinct from package metadata and can be retried")
