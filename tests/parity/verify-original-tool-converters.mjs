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

const component = readFileSync(resolve(source, "src/render/components/Tools/Index.vue"), "utf8")
const originalFilter = component.match(/return (label\.includes\(search\) \|\| search\.includes\(label\))/)?.[1]
assert.ok(originalFilter)
const match = Function("label", "search", "return " + originalFilter)
assert.equal(match("url parser", "show url parser tool"), true)
assert.equal(match("url parser", "parser"), true)
assert.deepEqual(Object.entries(Object.fromEntries(new URL("https://example.test/?z=x&10=a&2=b&z=y&01=c&4294967295=q").searchParams)),
  [["2", "b"], ["10", "a"], ["z", "y"], ["01", "c"], ["4294967295", "q"]])
assert.throws(() => base64ToText("Z\u0085g=="), /Incorrect base64/)
assert.equal(base64ToText("Z\u00a0g=="), "f")
assert.equal(base64ToText("Z\ufeffg=="), "f")
const urlEncodeStore = readFileSync(resolve(source, "src/render/components/Tools/UrlEncode/store.ts"), "utf8")
assert.match(urlEncodeStore, /encodeURIComponent/)
assert.match(urlEncodeStore, /decodeURIComponent/)
assert.equal(decodeURIComponent("a+b"), "a+b")
assert.throws(() => decodeURIComponent("%ff"), URIError)
console.log("Pinned reverse-label search, integer query keys, ECMAScript whitespace and URL component operations passed.")
