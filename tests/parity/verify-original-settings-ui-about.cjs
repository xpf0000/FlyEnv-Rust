// Execute fixed renderer/fork logic with an in-memory transport. No external destinations are contacted.
const assert = require("node:assert/strict")
const { execFileSync } = require("node:child_process")
const { createRequire } = require("node:module")
const { resolve, join } = require("node:path")
const { runInNewContext } = require("node:vm")
const original = resolve(process.argv[2])
const deps = createRequire(join(original, "package.json"))
const rev = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
const source = (file) =>
  execFileSync("git", ["-C", original, "show", rev + ":" + file], {
    encoding: "utf8",
  })
function load(file, imports, globals = {}, expose = "") {
  const raw = source(file)
  const script = file.endsWith(".vue")
    ? raw.match(/<script[^>]*>([\s\S]*?)<\/script>/)[1]
    : raw
  const code = deps("esbuild").transformSync(script + "\n" + expose, {
    loader: "ts",
    format: "cjs",
  }).code
  const module = { exports: {} }
  runInNewContext(
    code,
    {
      module,
      exports: module.exports,
      console: { log() {} },
      ...globals,
      require(name) {
        if (Object.hasOwn(imports, name)) return imports[name]
        if (name.startsWith("monaco-editor/esm/")) return {}
        throw Error(file + ": unexpected import " + name)
      },
    },
    { filename: file },
  )
  return module.exports
}
const json = (x) => JSON.parse(JSON.stringify(x))
const tick = () => new Promise((done) => setImmediate(done))

async function main() {
  const vue = deps("vue")
  const fonts = {
    queryLocalFonts: async () => [
      { family: "Zulu" },
      { family: "Arial" },
      { family: "Zulu" },
    ],
  }
  const font = load(
    "src/render/util/Font.ts",
    { vue, "@/util/Index": { reactiveBind: (v) => v } },
    { window: fonts },
  ).default
  await font.init()
  assert.deepEqual(json(font.familys), ["Arial", "Zulu"])
  fonts.queryLocalFonts = async () => {
    throw Error("denied")
  }
  await assert.rejects(font.init(), /denied/)
  assert.deepEqual(json(font.familys), ["Arial", "Zulu"])
  delete fonts.queryLocalFonts
  await font.init()
  const store = {
    config: { setup: { theme: "system", codeFont: "" } },
    editorConfig: { theme: "auto", fontSize: 16, lineHeight: 2 },
  }
  const editor = load("src/render/util/Editor.ts", {
    "@/store/app": { AppStore: () => store },
    "@/util/NodeFn": { nativeTheme: { shouldUseDarkColors: async () => true } },
  })
  const config = () => editor.EditorConfigMake("fixture", true, "on")
  assert.equal((await config()).theme, "vs-dark")
  assert.equal(
    (await config()).fontFamily,
    'Menlo, Monaco, "Courier New", monospace',
  )
  store.config.setup.theme = "light"
  assert.equal((await config()).theme, "vs-light")
  store.editorConfig.theme = "hc-black"
  store.config.setup.codeFont = "Fixture Mono"
  assert.equal((await config()).fontFamily, "Fixture Mono")
  assert.equal((await config()).theme, "hc-black")
  assert.equal((await config()).lineHeight, 2)

  const calls = [],
    timersById = new Map()
  let mounted,
    nextTimer = 0
  const actions = load(
    "src/render/components/About/index.vue",
    {
      vue: {
        ref: vue.ref,
        onMounted: (f) => {
          mounted = f
        },
        onUnmounted() {},
      },
      "@/store/app": {
        AppStore: () => ({ checkUpdate: (v) => calls.push(["check", v]) }),
      },
      "@/util/AsyncComponent": {},
      "@lang/index": { I18nT: (s) => s },
      "@/util/NodeFn": {
        app: { getVersion: async () => "fixture-version" },
        shell: { openExternal: (u) => calls.push(["open", u]) },
      },
      "@/util/IPC": {
        send: async (name) => {
          calls.push(["ipc", name])
          return "fixture"
        },
        off() {},
      },
    },
    {
      setTimeout(fn, ms) {
        assert.equal(ms, 800)
        timersById.set(++nextTimer, fn)
        return nextTimer
      },
      clearTimeout(id) {
        timersById.delete(id)
      },
    },
    "export {version,onIconClick,checkUpdate,toHome,openUrl}",
  )
  mounted()
  await tick()
  assert.equal(actions.version.value, "fixture-version")
  assert.equal(calls.length, 0)
  actions.checkUpdate()
  actions.toHome({ preventDefault() {} })
  for (let i = 0; i < 4; i++) actions.onIconClick()
  assert.equal(calls.length, 2)
  const reset = [...timersById.values()][0]
  reset()
  for (let i = 0; i < 5; i++) actions.onIconClick()
  assert.deepEqual(calls, [
    ["check", false],
    ["open", "https://flyenv.com"],
    ["ipc", "application:open-dev-window"],
  ])

  let platformArch = "arm64",
    upstream = "2.10.0",
    request,
    fail = false
  const fixture = load(
    "src/fork/module/App/index.ts",
    {
      "../Base": {
        Base: class {
          getAxiosProxy() {
            return false
          }
        },
      },
      "../../Fn": { machineId: async () => "fixture-only" },
      "@shared/ForkPromise": { ForkPromise: Promise },
      os: { arch: () => platformArch },
      axios: async (r) => {
        request = r
        if (fail) throw Error("offline")
        return { data: "version: " + upstream }
      },
      crypto: {},
      "@shared/utils": {
        isMacOS: () => true,
        isLinux: () => false,
        isWindows: () => false,
      },
      yamljs: deps("yamljs"),
      "@shared/compare-versions": load("src/shared/compare-versions.ts", {}),
      "../../util/Linux": {},
      "./GitHubAccount": { GitHubAccountService: class {} },
      "@shared/license": {},
    },
    { global: { Server: { APPVersion: "2.9.0" } } },
  ).default
  for (const arch of ["arm64", "x64"]) {
    platformArch = arch
    const got = await fixture.checkAppVersionUpdate()
    assert.equal(got.check, 1)
    assert(
      request.url.endsWith(
        arch === "arm64" ? "/latest-mac-arm64.yml" : "/latest-mac.yml",
      ),
    )
    assert(
      got.url.endsWith(
        arch === "arm64" ? "/FlyEnv-2.10.0-arm64.dmg" : "/FlyEnv-2.10.0.dmg",
      ),
    )
  }
  upstream = "2.9.0"
  assert.equal((await fixture.checkAppVersionUpdate()).check, 0)
  upstream = "2.8.0"
  assert.equal((await fixture.checkAppVersionUpdate()).check, -1)
  fail = true
  await assert.rejects(fixture.checkAppVersionUpdate(), /offline/)
  fail = false
  const payload = {
    email: "",
    country: "",
    message: "local fixture",
    version: "2.9.0",
  }
  await fixture.feedback(payload)
  assert.equal(request.method, "post")
  assert.equal(request.url, "https://api.one-env.com/api/app/feedback_app")
  assert.deepEqual(json(request.data), { uuid: "fixture-only", ...payload })

  const saved = new Map(),
    messages = [],
    timers = []
  let requests = 0,
    ok = false,
    sent
  const localStorage = {
    getItem: (k) => saved.get(k),
    setItem: (k, v) => saved.set(k, v),
  }
  const feedback = () =>
    load(
      "src/render/components/Feedback/store.ts",
      {
        vue,
        "@/util/Element": {
          MessageError: (v) => messages.push(v),
          MessageSuccess: (v) => messages.push(v),
        },
        "@lang/index": { I18nT: (v) => v },
        "@/util/NodeFn": { app: { getVersion: async () => "2.9.0" } },
        "@/util/IPC": {
          off() {},
          send(channel, op, body) {
            requests++
            sent = body
            return {
              then(fn) {
                fn("fixture", { code: ok ? 0 : 1 })
              },
            }
          },
        },
      },
      {
        localStorage,
        setInterval(cb) {
          timers.push(cb)
          return 1
        },
        clearInterval() {},
      },
    ).FeedbackStore
  const form = feedback()
  for (const length of [4, 1025]) {
    form.message = "x".repeat(length)
    await assert.rejects(form.send())
  }
  assert.equal(requests, 0)
  form.message = "hello"
  await assert.rejects(form.send())
  assert.equal(form.loading, false)
  assert.equal(form.message, "hello")
  assert.equal(saved.size, 0)
  ok = true
  await form.send()
  assert.deepEqual(json(sent), { ...payload, message: "hello" })
  assert.equal(form.time, 30)
  assert.deepEqual(Object.keys(JSON.parse(saved.get("App-Feedback"))).sort(), [
    "country",
    "email",
    "sendTime",
  ])
  await assert.rejects(form.send())
  assert.equal(requests, 2)
  assert(feedback().time > 0)
  console.log(
    "Verified pinned font enumeration and editor resolution, macOS update feeds/results, feedback fields, retries and cooldown using offline adapters.",
  )
}
main().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
