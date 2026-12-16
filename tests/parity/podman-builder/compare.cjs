// From FlyEnv-Rust with ../FlyEnv and its existing TS dependency:
// node tests/parity/podman-builder/compare.cjs
// No Podman, disk writes or service startup. Compare the data before YAML serialization.
const assert = require("node:assert/strict")
const { execFileSync } = require("node:child_process")
const { readFileSync } = require("node:fs")
const path = require("node:path").posix
const ts = require(path.resolve("../FlyEnv/node_modules/typescript"))
const rev = "c39c72d"
const oldDir = "src/render/components/Podman/"
const oldFiles = new Map()
function original(file) {
  if (!oldFiles.has(file))
    oldFiles.set(
      file,
      execFileSync("git", ["-C", "../FlyEnv", "show", rev + ":" + oldDir + file], { encoding: "utf8" }),
    )
  return oldFiles.get(file)
}

const base = { name: "box", dir: "/home/site/compose.yaml", flag: "box", mirror: "", comment: "" }
const zone = "Asia/Shanghai"
const sources = new Map()
function execute(key, read, exports, dependency) {
  if (!sources.has(key)) {
    const js = ts.transpile(read(), { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS })
    sources.set(key, new Function("require", "exports", "window", js))
  }
  sources.get(key)(dependency, exports, { Server: { Static: "static" } })
  return exports
}

function current(id) {
  if (id === "path") return path
  const file = path.resolve(__dirname, "../../../src/modules/Podman/Builder", id + ".ts")
  return execute(file, () => readFileSync(file, "utf8"), {}, current)
}
const { createForms, generate } = current("./Model")
const { categories, recipes } = current("./Catalog")
const groups = [...original("compose/composeBuild.vue").matchAll(/cate: '(\w+)',\s*sub: \[([^\]]*)\]/g)]
assert.deepEqual(
  categories,
  Object.fromEntries(
    groups.map(([, key, body]) => [key, [...body.matchAll(/'([^']+)'/g)].map((m) => m[1])]),
  ),
)
const aliases = {
  "Apache HTTP Server": "Apache",
  "Apache Tomcat": "Tomcat",
  "Go (Golang)": "Go",
  etcd: "Etcd",
  "Node.js": "NodeJS",
}
const names = Object.values(categories).flat()
assert.equal(names.length, 26)

function loadForms(lang, files) {
  const cache = new Map()
  const fs = {}
  for (const method of ["mkdirp", "copyFile", "writeFile"])
    fs[method] = (...args) => files.push([method, ...args])
  function load(id) {
    if (id.endsWith("Base"))
      return { default: { mirrorHost: () => "", dir: base.dir }, currentTimeZone: zone }
    if (id === "@/util/path-browserify") return path
    if (id === "@/util/NodeFn") return { fs }
    if (id === "@/store/app") return { AppStore: () => ({ config: { setup: { lang } } }) }
    if (id === "@lang/index") return { I18nT: (t) => t }
    if (id === "vue") return { reactive: (a) => a }
    const file = id.endsWith("/officialImages")
      ? "officialImages.ts"
      : "compose-build/Form/" + id.slice(2) + ".ts"
    if (cache.has(file)) return cache.get(file)
    const exports = {}
    cache.set(file, exports) // PHP imports its web servers, which also import PHP.
    return execute(file, () => original(file), exports, load)
  }
  return load
}

function intents(files) {
  const relative = (file) =>
    path.relative(path.join(path.dirname(base.dir), "flyenv-docker-compose"), file)
  const dirs = new Set(files.filter(([kind]) => kind === "mkdirp").map(([, dir]) => relative(dir)))
  const result = []
  for (const dir of dirs)
    if (![...dirs].some((d) => d.startsWith(dir + "/")))
      result.push({ kind: "mkdir", path: dir, content: "" })
  for (const [kind, a, b] of files) {
    if (kind === "writeFile") result.push({ kind: "write", path: relative(a), content: b })
    if (kind === "copyFile")
      result.push({
        kind: path.basename(a, ".conf").replace("docker-", ""),
        path: relative(b),
        content: "",
      })
  }
  return result
}

async function verify(lang, combined) {
  const files = []
  const load = loadForms(lang, files)
  const images = load("@/components/Podman/officialImages").OfficialImages
  const forms = createForms()
  const originals = {}
  for (const name of names) {
    const id = aliases[name] ?? name
    const imageKey = original("compose-build/" + id + ".vue").match(/OfficialImages\.(\w+)/)[1]
    assert.equal(recipes[name].image, images[imageKey].image)
    const form = (originals[name] = load("./" + id).default)
    const draft = forms[name]
    form.enable = combined
    if (combined) {
      if ("wwwRoot" in form) form.wwwRoot = draft.wwwRoot = "/source/" + id
      if ("docRoot" in form) form.docRoot = draft.docRoot = "public"
      if ("persistence" in form) form.persistence = draft.persistence = true
      form.version = draft.version = "7"
      form.ports[0].out = draft.localPorts[0] = "411"
    }
  }
  const expected = {}
  for (const name of names) {
    const selected = combined ? names : [name]
    files.length = 0
    const obj = await originals[name].build()
    // Five explicit corrections, anchored to original Vue image choices.
    if (["Bun", "Deno"].includes(name)) {
      obj[name.toLowerCase()] = obj.node
      delete obj.node
    }
    if (["Java", "Meilisearch", "Elasticsearch"].includes(name)) {
      const entry = Object.values(obj)[0]
      entry.image = images[name.toLowerCase()].image + ":" + entry.image.split(":").at(-1)
    }
    Object.assign(expected, obj)
    const preview = generate(base, selected, forms, zone, lang === "zh", name)
    assert.deepEqual(JSON.parse(preview.json), { services: obj })
    assert.deepEqual(preview.files, [])
    const saved = generate(base, selected, forms, zone, lang === "zh")
    const own = saved.files.filter((f) =>
      f.path.startsWith((aliases[name] ?? name).toLowerCase() + "/"),
    )
    assert.deepEqual(own, intents(files))
    if (!combined) {
      assert.deepEqual(saved.files, own)
      assert.deepEqual(JSON.parse(saved.json).services, obj)
    }
  }
  if (combined) {
    const request = generate(base, names, forms, zone, lang === "zh")
    assert.equal(Object.keys(expected).length, 26)
    assert.equal(request.files.length, 22)
    assert.deepEqual(JSON.parse(request.json), {
      services: expected,
      networks: { "flyenv-network": { driver: "bridge" } },
    })
  }
  console.log(
    rev,
    lang,
    combined ? "customized together" : "defaults separately",
    names.length,
    "matched",
  )
}
async function main() {
  for (const lang of ["zh", "en"]) for (const together of [false, true]) await verify(lang, together)
}
main().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
