// Run with node --experimental-transform-types tests/architecture/helper-tomcat.mjs
import assert from "node:assert/strict"
import { registerHooks } from "node:module"
import { validateSite } from "../../src/modules/Tomcat/SiteValidation.ts"

const site = { id: 1, name: " https://A.test:8443/entry ", root: "/apps",
  useSSL: true, autoSSL: true, port: { tomcat: 80, tomcat_ssl: 443 },
  ssl: { cert: "", key: "" }, tomcat: { contexts: [] } }
const check = (overrides={}, others=[]) => validateSite({...site, ...overrides}, others)
assert.equal(check().name,"a.test")
assert.deepEqual([...check().invalid], [])
assert.equal(site.port.tomcat, 80)
assert.deepEqual([...check({}, [{id:1,name:"a.test"}]).invalid], [])
assert.deepEqual([...check({}, [{id:2,name:" A.TEST "}]).invalid], ["domain"])
for (const name of ["", "*.*", "a..b", "-start", "invalid-", "a".repeat(64)+".test"]) {
  assert(check({ name }).invalid.has("domain"))
}
assert.deepEqual([...check({ autoSSL:false }).invalid], ["cert","key"])
assert.deepEqual([...check({ useSSL:false, autoSSL:false }).invalid], [])
assert(check({ root:"  " }).invalid.has("root"))
assert(check({ port:{ tomcat:80, tomcat_ssl:1.5 } }).invalid.has("https"))
for (const path of ["/", "/ok", "/some/dir-1_2.~"]) {
  const tomcat = { contexts:[{id:"a",path,docBase:"app"}, {id:"b",path,docBase:""}] }
  assert.deepEqual([...check({ tomcat }).invalid], ["path-b", "base-b"])
}
for (const path of ["", "test", "/.", "/..", "//", "/a/", "/a//b", "/a?b", "/a#b", "/a b", "/a\\b"]) {
  const tomcat = { contexts:[{id:"c",path,docBase:"app"}] }
  assert.deepEqual([...check({ tomcat }).invalid], ["path-c"])
}
console.log("PASS Tomcat form URL, same-type names, manual pair and Context validation")

registerHooks({
  resolve(id, context, next) {
    if (id === "nsh") return {shortCircuit:true,url:"data:text/javascript,export const signal=v=>()=>v"}
    if (id === "flyenv-native") return {shortCircuit:true,url:"data:text/javascript,export const FlyEnv={}"}
    if (id === "../../bridge" || id === "../lang") return next(id + "/index.ts",context)
    if (id === "./common") return next(id + ".ts",context)
    return next(id, context)
  },
})
const {bindDeployment} = await import("../../src/modules/Tomcat/Deployment.ts")
const live = {state:"running",generation:41,bin:"B"}
let active = true
let errors = [], starts = [], claims = [], confirmations = [], repairs = 0
const service = {
  control: async (...args) => {starts.push(args); return live},
  startVersion: async (...args) => {starts.push(args); return live},
  restartSaved: async (...args) => {starts.push(args); return live},
  specific: async (name, args) => {
    claims.push([name, args])
    return {certificateRequest:"owned"}
  },
}
bindDeployment(service, () => active, async receipt => {
  confirmations.push(receipt)
  throw Error("declined")
}, async () => {repairs++;return true}, e => errors.push(e.message))
assert.equal(await service.control("start","B",false),live)
assert.equal(await service.startVersion("B",false),live)
assert.equal(await service.control("stop","B"),live)
assert.equal(claims.length,0)
assert.equal(await service.control("start","B"),live)
assert.deepEqual(claims.splice(0),[["trustDeployment",{generation:41}]])
assert.deepEqual(confirmations,[{certificateRequest:"owned"}])
assert.deepEqual(errors.splice(0),["declined"])
assert.equal(starts.length,4)
service.specific=async()=>({certificateError:"The FlyEnv Helper is not installed",certificateNeedsHelper:true})
assert.equal(await service.restartSaved("B",40),live)
assert.deepEqual(starts.at(-1),["B",40])
assert.deepEqual(errors.splice(0),["FlyEnv needs to install a helper program"])
assert.equal(repairs,1)
active=false
await service.startVersion("B",true)
assert.equal(repairs,1)
console.log("PASS Tomcat foreground intent, saved restart, refusal and silent start")

const {afterTomcatRestart}=await import("../../src/modules/Hosts/SiteCertificates.ts")
const saved = {revision:"web",items:[{name:"site"}],staged:true,applyError:"failed"}
assert.equal(afterTomcatRestart(saved,{...saved,staged:false,applyError:null}),saved)
const repaired={...saved,revision:"sibling",staged:false,applyError:null}
assert.deepEqual(afterTomcatRestart(saved,repaired),{...saved,revision:"sibling"})
const external={...repaired,items:[{name:"different"}]}
assert.equal(afterTomcatRestart(saved,external),external)
console.log("PASS sibling leaf updates advance the Web revision without losing an independent failed apply")

const {tomcatFiles}=await import("../../src/modules/Tomcat/Files.ts")
const events=[]
const operation=name=>async(...args)=>events.push([name,...args])
const io={
  specific:operation("observe"), readConfig:operation("xml"), saveConfig:operation("save"),
  configToolsFor:key=>({defaults:()=>operation("default")(key),exportFile:operation("export")}),
  readLog:operation("log"),clearLog:operation("clear"),revealLog:operation("show")
}
const docs=tomcatFiles(io,async work=>{ events.push(["choice"]);return work() })
assert.equal(docs.tools("one").compareWithImported,true)
await docs.tools("one").defaultAvailable()
await docs.logState("two")
await docs.reveal("two")
await docs.tools("one").exportFile("ignored","body")
assert.deepEqual(events.splice(0),[
 ["observe","documentState",{kind:"one"}],["observe","documentState",{kind:"two"}],
 ["show","two"],["export","apache.conf","body"]
])
await docs.read("one")
await docs.tools("one").defaults()
await docs.save("xml","stamp")
await docs.log("site:3:host.test",{})
await docs.clear("two","cursor")
assert.deepEqual(events.splice(0),[
 ["choice"],["xml","one"],["choice"],["default","one"],["choice"],["save","xml","stamp"],
 ["choice"],["log","site:3:host.test",{}],["choice"],["clear","two","cursor"]
])
const plain=tomcatFiles(io)
assert.equal(plain.logState,undefined)
await plain.read("ordinary")
assert.deepEqual(events,[["xml","ordinary"]])
console.log("PASS Tomcat XML, defaults, console and site log authorization scope")
