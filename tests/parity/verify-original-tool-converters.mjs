import { strict as assert } from "node:assert"
import { readFileSync } from "node:fs"
import { resolve } from "node:path"
import { pathToFileURL } from "node:url"

const source = process.argv[2] ?? "../FlyEnv"
const utility = pathToFileURL(resolve(source, "src/render/util/Base64.ts"))
const { textToBase64, base64ToText } = await import(utility.href)
assert.equal(textToBase64("你好, 🌍\n"), "5L2g5aW9LCDwn4yNCg==")
assert.equal(textToBase64("你好, 🌍\n", { makeUrlSafe: true }), "5L2g5aW9LCDwn4yNCg")
assert.equal(textToBase64("😀", { makeUrlSafe: true }), "8J-YgA")
assert.equal(base64ToText("data:text/plain;base64, Zm9v\nYg=="), "foob")
assert.equal(base64ToText("8J-YgA=\n!", { makeUrlSafe: true }), "😀")
assert.throws(() => base64ToText("Zh=="), /Incorrect base64/)
assert.throws(() => base64ToText("Zg"), /Incorrect base64/)
assert.throws(() => base64ToText("Z#g=="), /Incorrect base64/)
assert.equal(base64ToText("/w=="), "�")

const path = resolve(source, "src/render/components/Tools/URLParse")
assert.match(readFileSync(resolve(path, "store.ts"), "utf8"), /this.urlDict = new URL\(this.url\)/)
assert.match(readFileSync(resolve(path, "index.vue"), "utf8"), /Object.fromEntries\(urlObject\?\.searchParams.entries\(\) \?\? \[\]\)/)
const url = new URL("https://local%20user:p%40ss@[::1]:3000/a?tag=one&tag=two&space=a+b&empty=#section")
assert.deepEqual([url.protocol,url.username,url.password,url.hostname,url.port,url.pathname,url.search],
  ["https:","local%20user","p%40ss","[::1]","3000","/a","?tag=one&tag=two&space=a+b&empty="])
assert.deepEqual(Object.fromEntries(url.searchParams.entries()), { tag: "two", space: "a b", empty: "" })
assert.throws(() => new URL("relative/file"), TypeError)

console.log("Pinned Base64 utility and URL tool's WHATWG parsing assertions passed.")
