// Execute the pinned Unix versionLocalFetch on a small virtual filesystem.
// A real /usr/local must not be modified to test the first-visit rule.
import assert from "node:assert/strict"
import { stripTypeScriptTypes } from "node:module"
import { posix } from "node:path"
import { runInNewContext } from "node:vm"

export async function checkDiscovery(read, part, versionFilterSame, versionSort) {
  const fn = read("src/fork/Fn.ts")
  const start = fn.indexOf("export function fetchPathByBin")
  const stop = fn.indexOf("/** 单路径调用", start)
  assert.ok(start >= 0 && stop > start)
  const code = stripTypeScriptTypes([
    fn.slice(start, stop),
    part("const versionCheckBin", "const versionSort"),
    part("const versionLocalFetch", "const versionMacportsFetch"),
  ].join("\n")).replace(/\bexport\s+/g, "")
  for (const name of ["Elasticsearch", "MeiliSearch", "OpenSearch", "Typesense", "ZincSearch"]) {
    const key = name.toLowerCase()
    const binary = key === "typesense" ? "typesense-server" : key
    const plugin = key === "opensearch"
    const source = read(plugin ? "plugins/opensearch/fork/OpenSearch/index.ts" : "src/fork/module/" + name + "/index.ts")
    const match = [...source.matchAll(/versionLocalFetch\(setup\?\.\w+\?\.dirs \?\? \[\],\s*'([^']+)',\s*'([^']+)'(?:,\s*\[\s*'([^']+)'\s*\])?\)/g)]
      .find(([, command]) => command === binary)
    assert.deepEqual(match?.slice(1), [binary, key, plugin ? "bin/opensearch" : undefined])

    // Each distinct binary reports the same release. This isolates the order
    // that a stable comparison preserves when selecting the default row.
    async function scan(folders, { custom = [], which, aliases = {}, cellars = [] } = {}) {
      const file = dir => posix.join(dir, binary)
      const files = new Set([...folders.map(file), ...Object.values(aliases)])
      const app = "/user/app"
      const directories = new Set(["/"])
      for (const path of [...files, ...Object.keys(aliases), file(app)]) {
        for (let dir = posix.dirname(path); dir !== "/"; dir = posix.dirname(dir)) directories.add(dir)
      }
      const real = p => aliases[posix.resolve(p)] ?? posix.resolve(p)
      const env = {
        dirname: posix.dirname, join: posix.join, isWindows: () => false,
        global: { Server: { AppDir: app } }, versionDirCache: {},
        realpathSync: real, existsSync: p => directories.has(real(p)) || files.has(real(p)),
        statSync: p => ({ isFile: () => files.has(p) }),
        getSubDirAsync: async p => [...directories].filter(d => d !== p && posix.dirname(d) === p).sort(),
        fetchBrewCellarDirs: async () => cellars,
        execPromiseWithEnv: async cmd => {
          assert.equal(cmd, "which " + binary)
          return { stdout: which ? file(which) + "\n" : "" }
        },
      }
      const locate = runInNewContext(code + "\nversionLocalFetch", env)
      const located = await locate(custom, match[1], match[2], match[3] && [match[3]])
      const rows = versionFilterSame(Array.from(located, item => ({ ...item, version: "2.19.0" })))
      return versionSort(rows).map(item => posix.dirname(item.bin))
    }
    const system = ["/usr/bin", "/opt/local/bin", "/usr/local/bin"]
    assert.deepEqual(await scan(system), [system[1], system[0]])
    assert.deepEqual(await scan(system, { which: system[2] }), [system[2], system[1], system[0]])
    assert.deepEqual(await scan([system[2]], { custom: ["/usr"] }), [])
    assert.deepEqual(await scan([system[2]], { custom: ["/usr/local"] }), [system[2]])
    assert.deepEqual(await scan(["/user/a", "/user/a/bin", "/user/a/sbin"], { custom: ["/user/a"] }),
      [plugin ? "/user/a/bin" : "/user/a"])
    assert.deepEqual(await scan(["/user/a", "/user/b"], { which: "/user/a" }), ["/user/a"])
    assert.deepEqual(await scan(["/user/actual"], { which: "/user/link",
      aliases: { ["/user/link/" + binary]: "/user/actual/renamed" } }), ["/user/actual"])
    assert.deepEqual(await scan(["/user/app/a", "/user/b"], { custom: ["/user/app", "/user/b"] }),
      ["/user/b", "/user/app/a"])
    assert.deepEqual(await scan(["/user/app/sub/1"], { custom: ["/user/app"] }), [])
    const cellar = "/user/" + key + "/Cellar"
    assert.deepEqual(await scan([cellar + "/other/1/bin", "/user/app/a", "/user/b", "/user/c"], {
      custom: ["/user/b"], which: "/user/c", cellars: [cellar],
    }), [cellar + "/other/1/bin", "/user/app/a", "/user/c", "/user/b"])
  }
  console.log("Five pinned fork entries and 50 original directory, alias, and tie-order checks verified")
}
