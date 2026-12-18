import assert from "node:assert/strict"
import { createHash, createPublicKey, publicDecrypt, constants } from "node:crypto"
import { createRequire } from "node:module"
import { readFile, writeFile, mkdir } from "node:fs/promises"
import { dirname, join, resolve } from "node:path"
import { pathToFileURL } from "node:url"

const [original, work] = process.argv.slice(2).map(p => resolve(p))
const require = createRequire(join(original, "package.json"))
const esbuild = require("esbuild")
const site = {
  id: 1731234567890, name: "localhost", alias: " www.example.test\r\n\n www.example.test\n api.example.test ",
  useSSL: false, autoSSL: false, ssl: { cert: "", key: "" },
  port: { nginx: 9090, nginx_ssl: 9443, apache: 9190, apache_ssl: 9543, caddy: 9290, caddy_ssl: 9643 },
  nginx: { rewrite: "try_files $uri /index.php;" }, root: "/fixture/站点 (Demo)", phpVersion: 83,
  mark: "站点备份", reverseProxy: [{ path: "/fixture", url: "http://localhost:9723" }],
  cronJobs: [{ id: "separate-owner", enabled: true }],
}
const first = structuredClone(site)
const second = { ...structuredClone(site), id: "park-fixture-0001", type: "php", useSSL: true,
  ssl: { cert: join(work, "missing.pem"), key: join(work, "missing.key") },
  port: Object.fromEntries(Object.entries(site.port).map(([k, v]) => [k, v + 1])) }
const hosts = [first, second]
const sourcePath = join(original, "src/fork/module/Host/HostFile.ts")
const modulePath = join(work, "original-host-file.mjs")
await esbuild.build({
  entryPoints: [sourcePath], bundle: true, platform: "node", format: "esm", outfile: modulePath, logLevel: "silent",
  plugins: [{ name: "isolate-file-access", setup(build) {
    build.onResolve({ filter: /^\.\.\/\.\.\/Fn$/ }, args => {
      assert.equal(resolve(args.importer), sourcePath)
      return { path: "private-fs", namespace: "fixture" }
    })
    build.onLoad({ filter: /^private-fs$/, namespace: "fixture" }, () => ({
      contents: 'export { readFile, writeFile } from "node:fs/promises"'
    }))
  }}],
})
const liveDir = join(work, "original-server")
await mkdir(liveDir)
globalThis.Server = { BaseDir: liveDir }
const file = join(liveDir, "host.json")
const backup = join(liveDir, "host.back.json")
const { fetchHostList, saveHostList } = await import(pathToFileURL(modulePath))
const consoleLog = console.log
// The original logs ciphertext; keep the fixture log limited to assertions.
console.log = () => {}
try {
  assert.deepEqual(await fetchHostList(), [])
  await writeFile(file, "\n")
  assert.deepEqual(await fetchHostList(), [])
  await writeFile(file, JSON.stringify(hosts))
  assert.deepEqual(await fetchHostList(), hosts)
  const diskAfterPlain = await readFile(file, "utf8")
  assert.match(diskAfterPlain, /^[A-Za-z0-9+/=]+$/)
  assert.deepEqual(await fetchHostList(), hosts)
  await saveHostList(hosts)
  assert.equal(hosts[0].type, "php")
  const diskAfterSave = await readFile(file, "utf8")
  assert.deepEqual(await fetchHostList(), hosts)
  await writeFile(join(work, "generated-host-plain.json"), JSON.stringify(hosts))
  for (const path of Object.values(second.ssl)) {
    await assert.rejects(readFile(path), { code: "ENOENT" })
  }
  assert.equal(await readFile(file, "utf8"), diskAfterSave)
  const originalFile = await readFile(sourcePath, "utf8")
  const legacyPublic = originalFile.match(/const RSAPublickKey = `([^`]+)`/)[1]
  const key = createPublicKey(legacyPublic)
  const width = key.asymmetricKeyDetails.modulusLength / 8
  const ciphertext = Buffer.from(diskAfterSave, "base64")
  assert.ok(ciphertext.length > width && ciphertext.length % width === 0)
  const decoded = []
  for (let i = 0; i < ciphertext.length; i += width) {
    decoded.push(publicDecrypt({ key, padding: constants.RSA_PKCS1_PADDING }, ciphertext.subarray(i, i + width)))
  }
  assert.deepEqual(JSON.parse(Buffer.concat(decoded).toString("utf8")), hosts)
  assert.equal(await readFile(file, "utf8"), diskAfterSave)
  await writeFile(join(work, "generated-host.json"), diskAfterSave)
  await writeFile(file, "corrupt-base64")
  await assert.rejects(fetchHostList, SyntaxError)
  assert.equal(await readFile(file, "utf8"), "corrupt-base64")
  assert.equal(await readFile(backup, "utf8"), "corrupt-base64")
} finally {
  console.log = consoleLog
}
const shared = join(original, "src/shared/siteRuntime.ts")
const { splitHostAliases, buildSiteHostnames, resolveSitePhpVersion, resolvePreferredWebServer } = await import(pathToFileURL(shared))
assert.deepEqual(splitHostAliases(site.alias), ["www.example.test", "www.example.test", "api.example.test"])
assert.deepEqual(buildSiteHostnames(site), ["localhost", "www.example.test", "api.example.test"])
assert.equal(resolveSitePhpVersion(site, [{ num: 82, version: "8.2.30" }, { num: 83, version: "8.3.32" }]).version, "8.3.32")
assert.equal(resolveSitePhpVersion(site, [{ num: "83" }]), undefined)
assert.equal(resolvePreferredWebServer({ type: "tomcat" }, new Set(), new Set()), "tomcat")
assert.equal(resolvePreferredWebServer({ type: "node" }, new Set(), new Set()), null)
assert.equal(resolvePreferredWebServer({ type: "php" }, new Set(["nginx"]), new Set(["caddy"])), "nginx")
console.log("PASS fixed original host writer/reader: missing/empty, plaintext conversion, Base64 chunk round trip, damaged backup, missing certificate paths, numeric and string IDs, Unicode, PHP fallback and aliases.")
console.log("Isolated fixture digest:", createHash("sha256").update(await readFile(join(work, "generated-host.json"))).digest("hex"))
