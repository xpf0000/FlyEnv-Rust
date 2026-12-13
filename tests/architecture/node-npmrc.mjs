import assert from "node:assert/strict"
import {names, choices, defaults, inspect, edit} from "../../src/modules/Nodejs/NpmMirrors.ts"

const urls = {
  npm: "https://registry.npmjs.org/",
  yarn: "https://registry.yarnpkg.com/",
  tencent: "https://mirrors.tencent.com/npm/",
  cnpm: "https://r.cnpmjs.org/",
  taobao: "https://registry.npmmirror.com/",
  npmMirror: "https://skimdb.npmjs.com/registry/",
  huawei: "https://repo.huaweicloud.com/repository/npm/",
}
const tails = {
  registry: "", disturl: "-/binary/node/", sass_binary_site: "node-sass", phantomjs_cdnurl: "phantomjs",
  chromedriver_cdnurl: "-/binary/chromedriver/", operadriver_cdnurl: "-/binary/operadriver/",
  electron_mirror: "-/binary/electron/", electron_builder_binaries_mirror: "-/binary/electron-builder-binaries/",
}
assert.deepEqual(names, Object.keys(tails))
assert.equal(inspect("").entries.size, 0)
for (const key of names) {
  assert.deepEqual(choices[key], Object.entries(urls).map(([title, base]) => ({title, value: base + tails[key]})))
  assert.equal(defaults[key], urls.npm + tails[key])
  for (const option of choices[key]) {
    const text = edit("", key, option.value)
    assert.equal(text, key + "=" + option.value)
    assert.equal(inspect(text).entries.get(key)?.value, option.value)
    assert.equal(edit(text, key, null), "")
  }
}
const untouched = [
  "# registry=" + urls.npm, ";disturl=" + urls.npm, "@example:registry=" + urls.yarn,
  "//registry.npmjs.org/:_authToken=$" + "{REGISTRY_TOKEN}",
  "audit=false", "custom=" + urls.npm,
  "phantomjs_cdnurl=https://custom.invalid/asset?a=b=c",
  "operadriver_cdnurl=https://registryXnpmjsXorg/root/", "",
].join("\r\n")
const text = untouched + "registry=" + urls.npm + "\r\n  registry = " + urls.cnpm +
  "  \r\n  disturl = " + urls.huawei + tails.disturl + "\r\n"
assert.equal(inspect(text).entries.get("registry").value, urls.npm)
assert.equal(inspect(text).entries.get("phantomjs_cdnurl").value, "https://custom.invalid/asset?a=b=c")
const linked = edit(text, "registry", urls.taobao)
assert.equal(linked, untouched + "registry=" + urls.taobao + "\r\n  registry = " + urls.taobao +
  "  \r\n  disturl = " + urls.taobao + tails.disturl + "\r\n")
assert.equal(edit(linked, "registry", null), untouched + "  disturl = " + urls.taobao + tails.disturl + "\r\n")
assert.equal(edit(untouched, "electron_mirror", defaults.electron_mirror),
  untouched + "electron_mirror=" + defaults.electron_mirror + "\r\n")
assert.equal(edit(linked, "disturl", defaults.disturl).split("\r\n").at(-2), "  disturl = " + defaults.disturl)
const annotated = 'registry=' + urls.npm + ' # retain\nelectron_mirror="' + urls.cnpm + 'binary/" ; keep'
assert.equal(edit(annotated, "registry", urls.taobao),
  'registry=' + urls.taobao + ' # retain\nelectron_mirror="' + urls.taobao + 'binary/" ; keep')
assert.equal(inspect("registry=").entries.size, 0)
assert.equal(edit("registry=", "registry", urls.yarn), "registry=" + urls.yarn)
for (const tail of [" ", "\t", " # keep", "  ; note", " ".repeat(100_000)]) {
  const line = "registry=" + tail
  assert.equal(inspect(line).entries.size, 0)
  assert.equal(edit(line, "registry", urls.huawei), "registry=" + urls.huawei + tail)
}
console.log("Node .npmrc: 56 mirror choices, linked changes, duplicate keys and untouched lines passed")
