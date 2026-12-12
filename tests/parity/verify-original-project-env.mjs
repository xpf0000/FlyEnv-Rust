// Replay FlyEnv's macOS project registration in memory. No launcher, IPC, profiles or shell.
import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { createRequire } from "node:module"
import { resolve } from "node:path"
import { Script } from "node:vm"
import { setImmediate as flush } from "node:timers/promises"

const repo = resolve(process.argv[2] ?? "../FlyEnv")
const pin = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
const dependency = createRequire(resolve(repo, "package.json"))
const ts = dependency("typescript")
const paths = dependency("pathe")

function compile(path) {
  const source = execFileSync("git", ["-C", repo, "cat-file", "blob", pin + ":" + path], { encoding: "utf8" })
  const { outputText } = ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  })
  const script = new Script(outputText, { filename: path })
  return (imports = {}) => {
    const exports = {}
    script.runInNewContext({
      exports, window: { Server: { isMacOS: true, isWindows: false } },
      require(name) {
        if (!Object.hasOwn(imports, name)) throw new Error("Unexpected import " + name)
        return imports[name]
      },
    })
    return exports
  }
}

const loadProject = compile("src/render/components/LanguageProjects/Project.ts")
const diagnostics = compile("src/shared/PerformanceDiagnostics.ts")()
const roadRunner = compile("src/render/components/RoadRunner/project.ts")({ "@/util/path-browserify": paths })
const directory = "/fixture/project one"
const env = directory + "/.flyenv"
const rr = directory + "/.rr.yaml"
const root = "/fixture/runtime A"
const other = "/fixture/runtime B"
const previous = "/fixture/another"
const key = "flyenv-projects-dirs"
const system = { id: "alpha", path: directory, binVersion: "", binPath: "" }
const bound = { ...system, binVersion: "1.3.14", binPath: root }
const first = 'export PATH="/fixture/runtime A:/fixture/runtime A/bin:/fixture/runtime A/sbin:$PATH" #FlyEnv-ID-alpha'
const switched = 'export PATH="/fixture/runtime B:/fixture/runtime B/sbin:$PATH" #FlyEnv-ID-alpha'
const header = "#!/bin/zsh\n"

function fixture({ dirs = [previous], flag = "bun", ready = true, hook, fault } = {}) {
  const files = new Map()
  const installed = new Set([root, root + "/bin", root + "/sbin", other, other + "/sbin"])
  const storage = new Map([[key, [...dirs]]])
  const calls = [], messages = []
  let failed = false
  const record = (op) => {
    calls.push(op)
    if (!failed && op === fault) {
      failed = true
      throw new Error("fault " + op)
    }
  }
  const fs = {
    async existsSync(path) { return files.has(path) || installed.has(path) },
    async readFile(path) {
      record("read " + path)
      // AppNodeFn.fs_readFile(strict=false) can return "" on an I/O failure.
      return fault === "empty-read" ? "" : files.get(path)
    },
    async writeFile(path, text) {
      record("write " + path)
      files.set(path, text)
    },
  }
  const localForage = {
    async getItem(key) { record("get " + key); return structuredClone(storage.get(key)) },
    async setItem(key, value) { record("set " + key); storage.set(key, structuredClone(value)) },
  }
  const controller = {
    async syncAllowedDirs(text) { record("allow " + text) },
    async ensure() { record("hook"); return hook ? hook() : { status: "ready" } },
  }
  const { Project } = loadProject({
    "@shared/PerformanceDiagnostics": diagnostics,
    "@/components/RoadRunner/project": roadRunner,
    "@/components/SwooleCli/project": {},
    "@/util/path-browserify": paths,
    "@/core/DataDirectoryStartup": { async ensureDataDirectoryReady() { record("ready"); return ready } },
    "@/components/Tools/ShellInitController": { default: controller },
    "@/util/NodeFn": { fs },
    "@/util/Element": { MessageError: text => messages.push(text) },
    localforage: { default: localForage },
    "@/components/Setup/store": { SetupStore: () => ({ isActive: false }) },
    "@/util/Index": { reactiveBind: item => item },
    "./ProjectItem": { ProjectItem: class { constructor(item) { Object.assign(this, item) } } },
    "@/util/AsyncComponent": { AsyncComponentShow: async () => ({ ...bound }) },
    "@/core/Base": {}, "@lang/index": {},
  })
  const project = new Project(flag)
  project.allDirs = [...dirs]
  project.projectEditComponent = async () => ({ default: {} })
  return { project, files, storage, calls, messages, apply: item => project.setDirEnv(item) }
}

const write = "write " + env
const save = "set " + key
const get = "get " + key
const allow = "allow " + previous + "\n" + directory
const restored = [save, "ready", get, "allow " + previous]
{
  const x = fixture()
  assert.equal(await x.apply(system), true)
  assert.equal(x.files.get(env), "")
  assert.deepEqual(x.calls, ["ready", write, save, "ready", get, allow, "hook"])
  assert.equal(await x.apply(bound), true)
  assert.equal(x.files.get(env), first) // An existing empty file gets no shebang.
  assert.deepEqual(x.storage.get(key), [previous, directory])
}
{
  const x = fixture()
  assert.equal(await x.apply(bound), true)
  assert.equal(x.files.get(env), header + first)
  const manual = '#!/bin/zsh\n  export USER_VALUE="kept"  \nexport PATH="/another:$PATH" #FlyEnv-ID-beta'
  x.files.set(env, "  " + manual + "\n \n" + first + "\n" + first + "\n")
  const next = { ...bound, binPath: other, binVersion: "1.2.23" }
  for (const item of [next, next, system]) {
    assert.equal(await x.apply(item), true)
    assert.equal(x.files.get(env), item === system ? manual : manual + "\n" + switched)
  }
  assert.deepEqual(x.storage.get(key), [previous, directory])
}
{
  const x = fixture()
  const missing = { ...bound, binPath: "/fixture/missing" }
  assert.equal(await x.apply(missing), true)
  assert.equal(x.files.has(env), false)
  x.files.set(env, header + first)
  assert.equal(await x.apply(missing), true)
  assert.equal(x.files.get(env), "#!/bin/zsh")
}
{
  const x = fixture({ flag: "roadrunner" })
  x.files.set(rr, "http:\n  address: 127.0.0.1:8080\n")
  assert.equal(await x.apply({ ...system, projectPort: 8123 }), true)
  assert.equal(x.files.get(rr), "http:\n  address: 127.0.0.1:8123\n")
  assert.deepEqual(x.calls.slice(0, 4), ["ready", "read " + rr, "write " + rr, write])
  const broken = fixture({ flag: "roadrunner", fault: "write " + rr })
  broken.files.set(rr, "address: 127.0.0.1:8080")
  await assert.rejects(broken.apply(system), /fault write/)
  assert.deepEqual(broken.calls, ["ready", "read " + rr, "write " + rr])
}
{
  const x = fixture({ ready: false })
  assert.equal(await x.apply(bound), false)
  assert.deepEqual(x.calls, ["ready"])
}
for (const fault of [allow, "hook"]) {
  const x = fixture(fault === allow ? { fault } : { hook: () => undefined })
  assert.equal(await x.apply(bound), false)
  assert.deepEqual(x.calls, ["ready", write, save, "ready", get, allow, ...(fault === allow ? [] : ["hook"]), ...restored])
  assert.deepEqual(x.storage.get(key), [previous])
  assert.equal(x.files.get(env), header + first)
}
{
  const x = fixture({ dirs: [previous, directory], hook: () => undefined })
  assert.equal(await x.apply(system), false)
  assert.deepEqual(x.calls, ["ready", write, save, "ready", get, allow, "hook"])
  assert.deepEqual(x.storage.get(key), [previous, directory])
}

// addProject returns void. All operations in this fixture are microtasks except our gate.
for (const result of [undefined, { status: "ready" }]) {
  const gate = Promise.withResolvers()
  const x = fixture({ hook: () => gate.promise })
  x.project.addProject()
  await flush()
  assert.equal(x.calls.at(-1), "hook")
  assert.equal(x.project.project.length, 0)
  assert.equal(x.storage.has("flyenv-bun-projects"), false)
  gate.resolve(result)
  await flush()
  assert.equal(x.project.project.length, result ? 1 : 0)
  assert.equal(x.storage.has("flyenv-bun-projects"), !!result)
  if (result) assert.deepEqual(x.storage.get("flyenv-bun-projects"), [{ ...bound, typeFlag: "bun" }])
  else assert.deepEqual(x.storage.get(key), [previous])
}

// Characterize failure modes of this revision. These are not recommended write policies.
{
  const x = fixture()
  x.files.set(env, "# hand-written\n#FlyEnv-ID-alphabet\n#FlyEnv-ID-beta")
  assert.equal(await x.apply(system), true)
  assert.equal(x.files.get(env), "# hand-written\n#FlyEnv-ID-beta") // substring, not exact ID
}
for (const fault of ["read " + env, write, "empty-read"]) {
  const x = fixture({ fault })
  x.files.set(env, "# keep this")
  assert.equal(await x.apply(bound), true)
  assert.equal(x.files.get(env), fault === "empty-read" ? first : "# keep this")
  assert.deepEqual(x.messages, fault === "empty-read" ? [] : ["Error: fault " + fault])
  assert.equal(x.calls.at(-1), "hook")
}
{
  const x = fixture({ fault: save })
  await assert.rejects(x.apply(system), /fault set/)
  assert.deepEqual(x.calls, ["ready", write, save])
  assert.deepEqual(x.project.allDirs, [previous, directory])
  assert.deepEqual(x.storage.get(key), [previous])
}
{
  const x = fixture({ fault: get })
  assert.equal(await x.apply(system), false)
  assert.deepEqual(x.calls, ["ready", write, save, "ready", get, save, "ready", get, "allow "])
  assert.deepEqual(x.storage.get(key), [])
}

console.log("PASS pinned macOS Project.setDirEnv file contents, registration order, hook failures and rollback")
