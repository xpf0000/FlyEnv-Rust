// Exercise the production TOML editor and check the retained Vue field contract.
import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { existsSync } from "node:fs"
import { registerHooks, stripTypeScriptTypes } from "node:module"
import { checkDiscovery } from "./search-discovery.mjs"

let labels
globalThis.searchLabels = (namespace, values) => {
  assert.equal(namespace, "meilisearchFields")
  labels = values
}
registerHooks({
  resolve(id, ctx, next) {
    if (id === "../../lang") return {
      url: "data:text/javascript,export const registerMessages=globalThis.searchLabels", shortCircuit: true,
    }
    return next(id === "./Fields" ? id + ".ts" : id, ctx)
  },
})
const { fields, groups, names, paths } = await import("../../src/modules/MeiliSearch/Fields.ts")
const { inspect, edit } = await import("../../src/modules/MeiliSearch/Directives.ts")
await import("../../src/modules/MeiliSearch/Hints.ts")

assert.equal(names.length, 28)
assert.deepEqual(groups.map(g => [g.title, g.names.length]), [
  ["General", 4], ["Network", 2], ["Security", 8], ["Performance", 2], ["Backup", 9], ["Experimental", 3],
])
assert.deepEqual(Object.keys(labels), names)
for (const name of names) {
  const f = fields[name]
  assert.equal(paths.has(name), !!f.picker)
  assert.ok(labels[name].length === 2 && labels[name].every(v => v.length > 0))
  const first = edit("# existing\n", name, f.value)
  assert.equal(first, name + " = " + (f.quoted ? JSON.stringify(f.value) : f.value) + "\n# existing\n")
  assert.equal(inspect(first).entries.get(name).value, f.value)
  assert.equal(edit(first, name, null), "# existing\n")
  for (const v of f.options ?? []) assert.equal(inspect(edit(first, name, v)).entries.get(name).value, v)
}

const original = process.argv[2] ?? "../FlyEnv"
if (process.argv[2] || existsSync(original + "/.git")) {
  const read = path => execFileSync("git", ["-C", original, "show",
    "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c:" + path], { encoding: "utf8" })
  // Execute the pinned, pure comparison functions without loading the fork or
  // touching system directories. Two paths survive, the first alias wins.
  const versions = read("src/fork/util/Version.ts")
  const part = (from, to) => {
    const start = versions.indexOf("export " + from)
    const end = versions.indexOf("export " + to)
    assert.ok(start > 0 && end > start)
    return versions.slice(start, end)
  }
  const comparator = stripTypeScriptTypes(read("src/shared/compare-versions.ts") + "\n" +
    part("function versionFixed", "const versionCheckBin") + part("const versionSort", "const versionBinVersionSync"))
  const { versionFilterSame, versionSort } = await import("data:text/javascript," + encodeURIComponent(comparator))
  for (const order of [["a","b"], ["b","a"]]) {
    const same = [{ bin: order[0], version: "1.24.0" }, { bin: order[1], version: "1.24" },
      { bin: order[0], version: "7.0" }, { bin: "new", version: "1.25" }]
    assert.deepEqual(versionSort(versionFilterSame(same)).map(row => row.bin), ["new", order[1], order[0]])
  }
  console.log("Original duplicate handling, tie order and trailing zero comparison verified")
  await checkDiscovery(read, part, versionFilterSame, versionSort)
  const source = read("src/render/components/MeiliSearch/Config.vue")
  const languages = ["en", "zh"].map(lang => JSON.parse(read("src/lang/" + lang + "/meilisearch.json")))
  const settings = [...source.matchAll(/name: '(\w+)',\s+value: '([^']*)',([\s\S]*?)tips\(\)/g)]
  assert.deepEqual(names, settings.map(m => m[1]))
  for (const [, key, value, body] of settings) {
    assert.equal(fields[key].value, value, key)
    assert.equal(fields[key].group, body.match(/type: '(\w+)'/)[1], key)
    assert.equal(!!fields[key].quoted, body.includes("isString: true"), key)
    assert.equal(fields[key].picker, body.includes("isFile: true") ? "file" :
      body.includes("isDir: true") ? "directory" : undefined, key)
    assert.deepEqual(fields[key].options ?? [], [...body.matchAll(/value: '([^']+)'/g)].map(v => v[1]), key)
    assert.deepEqual(labels[key], languages.map(l => l[key]), key)
  }
  console.log("All 28 Vue settings, field types, pickers, options and 56 localized hints match c39c72d")
}
const config = '# log_level = "OFF"\r\nlog_level_extra = "untouched"\r\nmaster_key = "secret=a#b" # keep\r\n[custom]\r\nlog_level = "TRACE"\r\n'
assert.equal(inspect(config).entries.get("master_key").value, "secret=a#b")
const updated = edit(config, "log_level", "DEBUG")
assert.equal(updated, config.replace('# log_level = "OFF"', 'log_level = "DEBUG"').replaceAll("\r\n", "\n"))
assert.equal(edit(updated, "log_level", "BOGUS"), updated)
const key = 'a=\\path#"with-quote'
const edited = edit(updated, "master_key", key)
assert.equal(inspect(edited).entries.get("master_key").value, key)
assert.ok(edited.includes(" # keep\n[custom]"))
assert.equal(edit(edited, "master_key", null), 'log_level = "DEBUG"\nlog_level_extra = "untouched"\n# keep\n[custom]\nlog_level = "TRACE"\n')
assert.equal(edit(edited, "max_indexing_threads", "0"), edited)
assert.equal(edit(edited, "not_in_contract", "1"), edited)
for (const unsafe of ['db_path = """foo\nbar"""\n', 'db_path = "one"\ndb_path = "two"\n']) {
  assert.equal(edit(unsafe, "db_path", "replacement"), unsafe)
}
console.log("Comments, quoted equals, inactive fields, unsupported syntax and unrelated keys preserved")
