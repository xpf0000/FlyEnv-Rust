import { strict as assert } from "node:assert"
import { execFileSync } from "node:child_process"
import { readFileSync } from "node:fs"
import { fields, names } from "../../src/modules/Minio/Fields.ts"

const original = path => execFileSync("git", ["-C", process.argv[2] ?? "../FlyEnv", "show",
  "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c:src/" + path], { encoding: "utf8" })
const vue = original("render/components/Minio/Config.vue")
const items = vue.split("const names: CommonSetItem[] = [")[1].split("let editConfig")[0]
  .split(/\n    \{\n/).slice(1)
assert.equal(items.length, 29)
assert.deepEqual(names, items.map(item => item.match(/name: '([^']+)'/)[1]))
const hints = JSON.parse(readFileSync("src/modules/Minio/Hints.ts", "utf8").split('registerMessages("minioFields", ')[1].trim().slice(0, -1))
const [en, zh] = ["en", "zh"].map(lang => JSON.parse(original("lang/" + lang + "/minio.json")))
items.forEach((item, index) => {
  const name = names[index]
  const field = fields[name]
  assert.equal(field.group, item.match(/type: '(.*?)'/)[1], name)
  assert.equal(field.value, item.match(/value: '(.*?)'/)[1], name)
  assert.equal(!!field.quoted, item.includes("isString: true"), name)
  assert.deepEqual(field.options ?? [], Array.from(item.matchAll(/label: '(.*?)'/g), m => m[1]), name)
  assert.deepEqual(hints[name], [en[name], zh[name]], name)
})
console.log("MinIO 29 fields match source order, groups, defaults, quotes, options and both locales")
