import assert from "node:assert/strict"
import { completeSiteTrust,siteTrustCommand } from "../../src/modules/Hosts/SiteCertificates.ts"
const saved={revision:"new",items:[{id:"first"}],applyError:null}
const withIntent={...saved,certificateRequest:"1234"}
const fail=()=>{throw Error("unexpected second operation")}
const current=()=>true
const approve=op=>op()
assert.equal(await completeSiteTrust(saved,current,fail,fail),saved)
const calls=[]
const commit=async args=>{calls.push(args);return true}
assert.deepEqual(await completeSiteTrust(withIntent,current,approve,commit),saved)
assert.deepEqual(calls.splice(0),[{ticket:"1234"}])
assert.deepEqual(await completeSiteTrust(withIntent,()=>false,approve,commit),saved)
assert.deepEqual(calls.splice(0),[{ticket:"1234",cancel:true}])
const decline=()=>{throw Object.assign(Error("declined"),{code:"windows_choice_cancelled"})}
assert.deepEqual(await completeSiteTrust(withIntent,current,decline,commit),{...saved,certificateError:"declined"})
assert.deepEqual(calls.splice(0),[{ticket:"1234",cancel:true}])
let n=0
const uncertain=async()=>{n++;throw Object.assign(Error("lost reply"),{code:"helperUncertain"})}
assert.deepEqual(await completeSiteTrust(withIntent,current,approve,uncertain),{...saved,certificateError:"lost reply"})
assert.equal(n,1)
let active=true
const leaveBeforeApproval=op=>{active=false;return op()}
assert.deepEqual(await completeSiteTrust(withIntent,()=>active,leaveBeforeApproval,commit),saved)
assert.deepEqual(calls.splice(0),[{ticket:"1234",cancel:true}])
const win=String.raw`\\?\c:\Users\Owner's 目录\FlyEnv-Root-CA.crt`
assert.equal(siteTrustCommand("windows",win),'certutil -addstore root "C:/Users/Owner\'s 目录/FlyEnv-Root-CA.crt"')
const linux=siteTrustCommand("linux","/var/user's profile/FlyEnv-Root-CA.crt")
assert(linux.includes("update-ca-certificates") && linux.includes("update-ca-trust extract"))
assert(linux.endsWith("sh '/var/user'\\''s profile/FlyEnv-Root-CA.crt'"))

// Tomcat's restart receipt and independent DNS warning belong to the
// committed deployment, including when Windows authorization is cancelled.
const tomcat={revision:"sni",items:[{id:78}],restart:{bin:"startup.bat",generation:19},warning:"dns"}
const authorized={...tomcat,certificateRequest:"t-78"}
assert.deepEqual(await completeSiteTrust(authorized,current,approve,commit),tomcat)
assert.deepEqual(calls.splice(0),[{ticket:"t-78"}])
assert.deepEqual(await completeSiteTrust(authorized,current,decline,commit),{...tomcat,certificateError:"declined"})
assert.deepEqual(calls.splice(0),[{ticket:"t-78",cancel:true}])
console.log("PASS Web and Tomcat registered trust, immutable receipt, cancel, leave, uncertain outcome and copy-only commands")
