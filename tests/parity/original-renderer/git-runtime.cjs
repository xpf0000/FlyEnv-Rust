const assert = require("node:assert/strict")
const fs = require("node:fs")
const { execFileSync, exec } = require("node:child_process")
const { promisify } = require("node:util")
const path = require("node:path")
const { Module } = require("node:module")
const original = process.argv[2]
const originalGate = process.argv[3]
const file = "src/fork/module/Git/index.ts"
const { transformSync } = require(path.join(original, "node_modules/esbuild"))
const ts = execFileSync("git", ["-C", original, "show", originalGate + ":" + file], {encoding:"utf8"})
const mod = new Module(path.join(original, file))
let cleanCount = 0
let mode = "fixture"
const calls = []
const fixture = {
  '"git" --version': { stdout: " git version 2.49.0\n", stderr: "unused" },
  '"which" git': { stdout: " /private/tmp/git fixture/bin/git\n", stderr: "" },
  '"ssh" -V': { stdout: "", stderr: " OpenSSH fixture\n" },
}
const execPromiseWithEnv = (command, options) => {
  calls.push(command)
  assert.deepEqual(options, { cwd: undefined, windowsHide: true })
  if (mode === "actual") return promisify(exec)(command, { ...options, shell:"/bin/zsh", env:{PATH:"/usr/bin:/bin"} })
  if (mode === "missing" && command === '"git" --version') throw Error("missing git")
  if (fixture[command]) return fixture[command]
  throw Error("missing git-lfs")
}
mod.require = name => {
  switch (name) {
    case "../Base": return { Base: class {} }
    case "@shared/ForkPromise": return { ForkPromise: Promise }
    case "../../Fn": return { execPromiseWithEnv }
    case "@shared/utils": return { isWindows: () => false, isMacOS: () => true, isLinux: () => false }
    case "@shared/EnvSync": return { clean() { cleanCount++ } }
    default: return require(name)
  }
}
mod._compile(transformSync(ts,{ loader:"ts",format:"cjs" }).code, file)
const api = mod.exports.default

;(async () => {
  assert.deepEqual(await api.checkInstalled(), { installed:true, version:"git version 2.49.0" })
  assert.equal(cleanCount, 1)
  const data = await api.check()
  assert.equal(data.platform, "macOS")
  assert.equal(data.arch, "arm64")
  assert.equal(data.installed, true)
  assert.deepEqual(data.items, [
    { label:"Git Version",ok:true,value:"git --version",message:"git version 2.49.0" },
    { label:"Git Path",ok:true,value:"which git",message:"/private/tmp/git fixture/bin/git" },
    { label:"SSH",ok:true,value:"ssh -V",message:"OpenSSH fixture" },
    { label:"Git LFS",ok:false,value:"git-lfs --version",message:"missing git-lfs" },
  ])
  assert.deepEqual(calls, ['"git" --version','"git" --version','"which" git','"ssh" -V','"git-lfs" --version'])
  mode = "missing"
  assert.deepEqual(await api.checkInstalled(), { installed:false,version:"missing git" })
  assert.equal(cleanCount,2)
  assert.deepEqual((await api.check()).items.map(x=>x.ok),[false,true,true,false])
  assert.deepEqual(await api.allInstalledVersions(),[])
  assert.deepEqual(await api.fetchAllOnlineVersion(),[])
  assert.deepEqual(api.getConfigFiles(),[])
  assert.deepEqual(api.getLogFiles(),[])
  mode = "actual"
  const live = await api.check()
  assert.equal(live.items[0].ok,true)
  assert.equal(live.items[1].message,"/usr/bin/git")
  assert.equal(live.items[2].ok,true)
  console.log("PASS scoped read-only pinned Git source check", JSON.stringify(live))
})().catch(e=>{ console.error(e); process.exit(1) })
