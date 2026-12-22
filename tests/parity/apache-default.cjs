// Compare the complete private pair with the original #resetConf implementation.
// Only run the fixed source fragment against a read-only input and an in-memory sink.
const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
const {execFileSync} = require("node:child_process")
const {createHash} = require("node:crypto")
const {stripTypeScriptTypes} = require("node:module")
const [, , base, bin] = process.argv
const code = execFileSync("git", ["-C", path.resolve(__dirname, "../../../FlyEnv"), "show",
  "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c:src/fork/module/Apache/index.ts"], {encoding:"utf8"})
const start = code.indexOf("let defaultFile = ", code.indexOf("#resetConf(version:"))
const end = code.indexOf("await writeFile(defaultFileBack, content)", code.indexOf("const pidFile =", start))
assert(start > 0 && end > start)
const source = code.slice(start, end) + "await writeFile(defaultFileBack, content)"
const writes = new Map()
const args = {
  version: {bin, path:path.dirname(path.dirname(bin))},
  global: {Server:{BaseDir:base, ApacheDir:path.join(base,"apache")}},
  join:path.join, dirname:path.dirname, isAbsolute:path.isAbsolute, pathFixedToUnix:s=>s,
  md5:s=>createHash("md5").update(s).digest("hex"), isWindows:()=>false,
  existsSync:file=>!file.startsWith(base + "/") && fs.existsSync(file),
  execPromise:async ()=>({stdout:execFileSync(bin,["-V"])}),
  mkdirp:async ()=>{}, readFile:fs.promises.readFile, writeFile:async (file,text)=>writes.set(file,text),
  on:()=>{}, AppLog:()=>{}, I18nT:()=>{}, console:{log:()=>{}},
}
const AsyncFunction = (async()=>{}).constructor
new AsyncFunction(...Object.keys(args),"return (async()=>{" + stripTypeScriptTypes("async function reset() {" + source + "} ") + " return reset()})()")(...Object.values(args)).then(()=>{
  assert.equal(writes.size,2)
  for (const [file,text] of writes) {
    assert(fs.readFileSync(file).equals(Buffer.from(text)), file)
    console.log("original byte match", path.basename(file), Buffer.byteLength(text))
  }
}).catch(error => {
  // A rejected comparison must fail even under --unhandled-rejections=warn.
  console.error(error)
  process.exitCode = 1
})
