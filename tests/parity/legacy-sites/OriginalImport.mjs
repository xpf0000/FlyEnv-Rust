import assert from "node:assert/strict"
import { copyFile, mkdir, readFile, stat, writeFile } from "node:fs/promises"
import { join, dirname, resolve } from "node:path"
import { createRequire } from "node:module"

const [original, work] = process.argv.slice(2).map(p => resolve(p))
const require = createRequire(join(original, "package.json"))
const { transform } = require("esbuild")
const raw = await readFile(join(original, "src/render/components/Host/Index.vue"), "utf8")
const start = raw.indexOf("  const doImport = ")
const end = raw.indexOf("  const openHosts = ", start)
assert.ok(start > 0 && end > start)
const { code } = await transform(raw.substring(start, end) + "\nreturn doImport;", { loader: "ts" })
const renderer = new Function("dialog", "fs", "hosts", "window", "reactive", "join", "dirname", "MessageError", "I18nT", "hostsSettings", code)
const exportDir = join(work, "renderer-backup")
const root = join(work, "renderer-destination")
for (const folder of [exportDir, ...["nginx", "apache", "rewrite"].map(a => join(root, "vhost", a))]) {
  await mkdir(folder, { recursive: true })
}
const exported = join(exportDir, "hosts-custom.json")
const fixture = {
  id: 17, name: "localhost", alias: "", useSSL: false,
  ssl: { cert: "", key: "" }, port: { caddy: 7991 }, nginx: { rewrite: "" }, root: "/fixture/site-a",
}
await writeFile(join(exportDir, "localhost.nginx.conf"), "fixture custom Nginx bytes\n")
const prior = { id: 1001, name: "preserved.test" }
let releaseFiles
const sidecarsAllowed = new Promise(resolve => { releaseFiles = resolve })
const sidecarsCopied = Promise.withResolvers()
const copies = []
let errors, hosts, sourceRead, syncs, picker, fileSize
const fs = {
  stat: async path => fileSize ?? await stat(path),
  readFile: path => ({
    then(callback) {
      sourceRead = readFile(path, "utf8").then(callback)
      return sourceRead
    }
  }),
  writeFile,
  existsSync: async path => await sidecarsAllowed.then(() => stat(path).then(() => true, () => false)),
  copyFile: (from, to) => {
    const promise = copyFile(from, to)
    copies.push(promise)
    if (copies.length === 2) sidecarsCopied.resolve()
    return promise
  }
}
const doImport = renderer(
  { showOpenDialog: () => ({ then: callback => { picker = callback } }) },
  fs, { get value() { return hosts } }, { Server: { BaseDir: root } }, x => x,
  join, dirname, message => errors.push(message), key => key, { sync: async () => { syncs++; return false } }
)
async function apply(raw, select = { canceled: false, filePaths: [exported] }) {
  hosts = [prior]
  await writeFile(exported, raw)
  await writeFile(join(root, "host.json"), JSON.stringify(hosts))
  errors = []
  syncs = 0
  sourceRead = undefined
  doImport()
  await picker(select)
  await sourceRead
}
const duplicateDomain = { ...fixture, id: "park02", root: "/fixture/site-b", port: { caddy: 7992 } }
const legitimate = JSON.stringify([fixture, duplicateDomain])
await apply(legitimate, { canceled: true, filePaths: [] })
assert.deepEqual(hosts, [prior]); assert.equal(sourceRead, undefined)
fileSize = { size: 5 * 1024 * 1024 + 1 }
await apply(legitimate)
assert.deepEqual(errors, ["base.fileBigErr"]); assert.deepEqual(hosts, [prior]); assert.equal(syncs, 0)
fileSize = { size: 5 * 1024 * 1024 }
await apply(legitimate)
assert.deepEqual(hosts, [fixture, duplicateDomain])
assert.equal(syncs, 1)
assert.equal(await readFile(join(root, "host.json"), "utf8"), legitimate)
assert.equal(copies.length, 0, "sidecar existence checks still pending when sync already began")
releaseFiles()
await sidecarsCopied.promise
assert.equal(copies.length, 2)
await Promise.all(copies)
for (const { id } of hosts) {
  assert.equal(await readFile(join(root, "vhost/nginx", id + ".conf"), "utf8"), "fixture custom Nginx bytes\n")
}
await apply("not json")
assert.deepEqual(errors, ["base.fail"]); assert.deepEqual(hosts, [prior]); assert.equal(syncs, 0)
await apply('[{"name":"missing required fields"}]')
assert.deepEqual(errors, ["base.fail"]); assert.deepEqual(hosts, [prior]); assert.equal(syncs, 0)
await assert.rejects(apply('{"notAnArray":true}'), TypeError)
await assert.rejects(apply("[null]"), TypeError)
await apply("[]")
assert.deepEqual(hosts, []); assert.equal(await readFile(join(root, "host.json"), "utf8"), "[]"); assert.equal(syncs, 1)
console.log("PASS original renderer import: cancel, exact 5 MiB limit, malformed/missing keys, unchecked shape exceptions, replacement/empty-array, domain-named sidecars map to distinct IDs, and independent sync failure leaves saved registration.")
