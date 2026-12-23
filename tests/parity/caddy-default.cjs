// Execute only the pinned initConfig body, without touching the original profile.
const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
const { execFileSync } = require("node:child_process")
const { stripTypeScriptTypes } = require("node:module")
const base = process.argv[2]
const read = name => execFileSync("git", ["-C", path.resolve(__dirname, "../../../FlyEnv"),
  "show", "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c:" + name], {encoding:"utf8"})
const code = read("src/fork/module/Caddy/index.ts")
const start = code.indexOf("const baseDir =",code.indexOf("initConfig():"))
const end = code.indexOf("resolve(iniFile)",start)
assert(start > 0 && end > start)
const template = read("static/tmpl/macOS/Caddyfile")
const writes = new Map()
const args = {
  global:{Server:{BaseDir:base, Static:"static"}}, join:path.join,
  existsSync:()=>false, on:()=>{}, AppLog:()=>{}, I18nT:()=>{}, mkdirp:async()=>{},
  pathFixedToUnix:path.posix.normalize,
  readFile:async file=>{assert.equal(file,"static/tmpl/Caddyfile");return template},
  writeFile:async (file,body)=>writes.set(file,body)
}
const AsyncFunction = (async()=>{}).constructor
const source = stripTypeScriptTypes("async function init() {" + code.slice(start,end) + "}")
new AsyncFunction(...Object.keys(args),source + "\nreturn init()")(...Object.values(args)).then(()=>{
  assert.deepEqual([...writes.keys()].map(f=>path.basename(f)),["Caddyfile","Caddyfile.default"])
  for(const [file,body] of writes) {
    assert(fs.readFileSync(file).equals(Buffer.from(body)),file)
    console.log("original byte match",path.basename(file),Buffer.byteLength(body))
  }
}).catch(error=>{console.error(error);process.exitCode=1})
