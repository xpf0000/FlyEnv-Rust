// Node 24. Production request decoding, version-page task and PTY connection.
// Only the native bridge, signals and notification presentation are replaced.
import assert from "node:assert/strict"
import {registerHooks} from "node:module"

const imports = {
  nsh: "export function signal(value) { const read = () => value; read.set = next => { value = next }; return read }",
  "flyenv-native": "export const FlyEnv = { request: (...args) => globalThis.native(...args) }",
  "../../../core/Notification": `
    export const notice = () => globalThis.currentNotice
    notice.set = value => { globalThis.currentNotice = value }
    export function recordNotice(key, detail) { globalThis.recorded = {key, detail} }
    export function notify(key) { notice.set({key}) }
    export function fail(error) { globalThis.errors.push(error) }
  `,
}
registerHooks({resolve(name, context, next) {
  if (Object.hasOwn(imports, name)) return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(imports[name]) }
  if (name.startsWith(".") && !name.endsWith(".ts"))
    return next(name + (/\/(lang|bridge)$/.test(name) ? "/index.ts" : ".ts"), context)
  return next(name, context)
}})
const {packageUpdates} = await import("../../src/components/VersionManager/brew/Updates.ts")
const brewUpdates = scope => packageUpdates(scope).brew
const settle = () => new Promise(resolve => setImmediate(resolve))
const backend = {}
globalThis.errors = []
let calls = []
globalThis.native = async (route, body) => {
  const args = JSON.parse(body)
  calls.push([route,args])
  assert.ok(backend[route], route)
  return JSON.stringify(await backend[route](args))
}
const deferred = () => Promise.withResolvers()
let open, read, refresh, installed, updates, close
const selection = {managerPath:"/fixture/brew",name:"test",version:"2",fingerprint:"abc"}
const scope = {}
const controller = brewUpdates(scope)
assert.equal(controller,brewUpdates(scope))
assert.notEqual(controller,brewUpdates({}))
const owner = {
  module:"fixture",
  installed() { installed++; return refresh.promise },
  catalog() { updates++; throw new Error("broken catalog") },
}
const reset = () => {
  calls = []
  installed = updates = close = 0
  open = deferred()
  read = deferred()
  refresh = deferred()
}
const count = name => calls.filter(([route]) => name === route).length
const done = {code:0,finished:true,canceled:false,data:"Done",next:1,error:null,more:false,truncated:false}
backend["fixture.brewPrepare"] = () => ({previewId:"capability",module:"fixture",targets:[],snapshot:{conflicts:[{formula:"homebrew/core/mysql",version:"9.6.0"}]}})
backend["fixture.brewUpgrade"] = backend["fixture.brewCleanup"] = () => open.promise
backend["fixture.brewCancel"] = () => true
backend["terminal.read"] = () => read.promise
backend["terminal.write"] = backend["terminal.resize"] = () => null
backend["terminal.close"] = () => { close++; return done }

reset()
await Promise.all([controller.prepare(owner,selection), controller.prepare(owner,selection)])
assert.equal(count("fixture.brewPrepare"),1)
controller.decline()
controller.confirm(true)
assert.equal(count("fixture.brewUpgrade"),0)
await controller.prepare(owner,selection)
controller.confirm(false)
controller.confirm(true)
controller.cleanup(owner, selection)
controller.cancel()
controller.cancel()
assert.equal(count("fixture.brewUpgrade"),1)
assert.equal(calls.find(([k]) => k === "fixture.brewUpgrade")[1].unlinkConflicts,true)
assert.equal(calls.find(([k]) => k === "fixture.brewUpgrade")[1].keepOldVersions,false)
assert.equal(count("fixture.brewCancel"),1)
assert.equal(count("fixture.brewCleanup"),0)
open.resolve({id:1})
await settle()
assert.deepEqual(calls.filter(([k])=>k==="terminal.write").map(([,a])=>a.data),["\x03"])
assert.equal(count("terminal.read"),1)
read.resolve({...done,code:130,canceled:true})
await settle()
assert.equal(controller.phase(),"refreshing")
controller.dismiss()
assert.equal(controller.visible(), true)
assert.deepEqual([installed,updates,close],[1,1,1])
refresh.resolve(true)
await settle()
assert.equal(controller.phase(),"failed")
assert.match(controller.diagnostic(),/broken catalog/)
controller.dismiss()
console.log("Passed one preview, cancellation before receipt, single Ctrl+C, exit with refresh failure")

reset()
owner.catalog = () => { updates++; return true }
assert.ok(globalThis.currentNotice)
controller.cleanup(owner, selection)
assert.equal(globalThis.currentNotice, null)
open.resolve({id:2})
await settle()
const first = read
read = deferred()
first.resolve({...done,code:null,finished:false,data:"x".repeat(70000),more:true})
await new Promise(resolve=>setTimeout(resolve,20))
let history = ""
const detach = controller.bind({focus(){},reset(){},write(s){history += s}})
assert.equal(history.length,65536)
detach()
controller.resize(93,33)
controller.write("y")
controller.write("\r")
await settle()
assert.deepEqual(calls.filter(([k])=>k==="terminal.write").map(([,a])=>a.data),["y","\r"])
assert.equal(calls.filter(([k])=>k==="terminal.resize").at(-1)[1].cols,93)
read.resolve(done)
refresh.resolve(false)
await settle()
assert.equal(controller.phase(),"refreshFailed")
assert.deepEqual([installed,updates,close],[1,1,1])
assert.equal(count("fixture.brewCleanup"),1)
controller.dismiss()
console.log("Passed 65536 tail, reattachment, resize and ordered input, independent refresh without replay")

reset()
const visible = brewUpdates({})
const unbind = visible.bind({focus(){},reset(){},write(){}})
const prior = globalThis.currentNotice
visible.cleanup(owner, selection)
open.resolve({id:12})
await settle()
read.resolve({...done,code:7})
refresh.resolve(true)
await settle()
assert.equal(visible.phase(),"failed")
assert.equal(visible.diagnostic(),"")
assert.ok(visible.error().includes("7"))
assert.equal(globalThis.currentNotice,prior)
assert.equal(globalThis.recorded.detail,visible.error())
unbind()
visible.dismiss()
reset()
const unrelated = globalThis.currentNotice = {key:"another operation"}
controller.cleanup(owner, selection)
assert.equal(globalThis.currentNotice, unrelated)
open.reject(new Error(JSON.stringify({code:"catalogChanged",message:"changed"})))
await settle()
assert.equal(controller.phase(),"failed")
assert.deepEqual([installed,updates,close],[0,0,0])
controller.dismiss()
reset()
controller.cleanup(owner, selection)
open.resolve({id:3})
await settle()
read.reject(new Error("transport lost after submit"))
await settle()
assert.equal(controller.phase(),"unknown")
controller.dismiss()
assert.equal(controller.busy(),true)
controller.cleanup(owner, selection)
assert.equal(count("fixture.brewCleanup"),1)
assert.deepEqual([installed,updates,close],[0,0,0])
assert.deepEqual(errors,[])
console.log("Passed known failure and unknown command outcome without false refresh or replay")
reset()
const crashed = brewUpdates({})
crashed.cleanup(owner,selection)
open.reject(new Error(JSON.stringify({code:"worker",message:"worker exited"})))
await settle()
assert.equal(crashed.phase(),"unknown")
crashed.dismiss()
crashed.cleanup(owner,selection)
assert.equal(crashed.busy(),true)
assert.equal(count("fixture.brewCleanup"),1)
assert.deepEqual([installed,updates,close],[0,0,0])
console.log("Passed native worker loss without replay")

reset()
const extension = brewUpdates({})
const bin = "/test/8.4/sbin/php-fpm", name = "shivammathur/extensions/yaml@8.4"
let files = 0
const related = { ...owner, relatedBin:bin, related() { files++; return false } }
backend["fixture.relatedInstall"] = () => open.promise
extension.installRelated(related, selection.managerPath, name)
extension.installRelated(related, selection.managerPath, name)
assert.equal(extension.relatedBin(),bin)
assert.equal(extension.busy(),true)
assert.equal(count("fixture.relatedInstall"),1)
const { session: request, ...target } = calls[0][1]
assert.equal(request.confirmed,true)
assert.deepEqual(target,{ source:"brew", managerPath:selection.managerPath, bin, name })
open.resolve({id:4})
await settle()
read.resolve({...done,postprocessError:"missing library"})
await settle()
assert.equal(extension.phase(),"refreshing")
await extension.prepare(owner,selection)
assert.equal(count("fixture.brewPrepare"),0)
refresh.resolve(true)
await settle()
assert.equal(extension.phase(),"postprocessFailed")
assert.match(extension.diagnostic(),/missing library/)
assert.deepEqual([files,installed,updates,close],[1,1,1,1])
assert.equal(count("fixture.relatedInstall"),1)
assert.equal(extension.visible(),true)
await extension.prepare(owner,selection)
assert.equal(extension.relatedBin(),"")
assert.equal(extension.visible(),false)
assert.equal(count("fixture.brewPrepare"),1)
extension.decline()
console.log("Passed per-installation extension ownership and independent partial failure without replay")

reset()
const pending = deferred()
backend["fixture.brewPrepare"] = () => pending.promise
const late = extension.prepare(related,{...selection,relatedBin:bin})
extension.releasePreview(related)
assert.equal(extension.busy(),false)
assert.equal(extension.relatedBin(),"")
const other = {...related,relatedBin:"/second/php-fpm"}
backend["fixture.brewPrepare"] = () => ({previewId:"next",module:"fixture",targets:[]})
await extension.prepare(other,{...selection,relatedBin:other.relatedBin})
pending.resolve({previewId:"late",module:"fixture",targets:[]})
await late
assert.equal(extension.preview().previewId,"next")
assert.equal(extension.relatedBin(),other.relatedBin)
extension.releasePreview(related)
assert.equal(extension.busy(),true)
extension.releasePreview(other)
assert.equal(extension.busy(),false)
assert.equal(count("fixture.brewUpgrade"),0)
extension.installRelated(related, selection.managerPath, name)
extension.releasePreview(related)
assert.equal(extension.busy(),true)
open.resolve({id:5})
await settle()
read.resolve(done)
refresh.resolve(true)
await settle()
assert.equal(extension.phase(),"refreshFailed")
assert.equal(count("fixture.relatedInstall"),1)
extension.dismiss()
console.log("Passed closing a pending preview without affecting another owner or a submitted PTY")
reset()
extension.installRelated(related,selection.managerPath,name)
open.resolve({id:6})
await settle()
read.reject(new Error("transport lost after submit"))
await settle()
extension.dismiss()
extension.releasePreview(related)
assert.equal(extension.busy(),true)
extension.installRelated(related,selection.managerPath,name)
assert.equal(count("fixture.relatedInstall"),1)
console.log("Passed unknown submission remains locked after closing the extension drawer")

reset()
const port = packageUpdates({}).port
const portOwner = { ...related, source:"port", related:() => true }
port.installRelated(portOwner,"/fixture/port","php84-xdebug")
assert.equal(calls[0][1].source,"port")
assert.equal(port.port(),true)
open.resolve({id:7})
await settle()
read.resolve({...done,postprocessError:"missing xdebug.so"})
refresh.resolve(true)
await settle()
assert.equal(port.status(),"brewTask.portPartial")
assert.match(port.diagnostic(),/missing xdebug.so/)
assert.equal(count("fixture.relatedInstall"),1)
port.dismiss()
assert.equal(port.visible(),false)
console.log("Passed MacPorts command source, partial success and terminal dismissal")

// The installer has its own interactive confirmation. Exit 0 also covers N.
{
  const installer = brewUpdates({})
  backend["fixture.brewSetup"] = () => open.promise
  const redetect = deferred()
  backend["application.redetectEnvironment"] = () => redetect.promise
  let reloads = 0
  const remove = installer.watchSetup(async () => { reloads++ })
  reset()
  installer.setup(owner, true)
  installer.setup(owner, false)
  installer.cleanup(owner, selection)
  assert.equal(count("fixture.brewSetup"), 1)
  assert.equal(calls.find(([k]) => k === "fixture.brewSetup")[1].chinese, true)
  assert.equal(count("fixture.brewCleanup"), 0)
  open.resolve({id:10})
  await settle()
  read.resolve(done)
  await settle()
  assert.equal(installer.finished(), true)
  assert.equal(installer.visible(), true)
  assert.equal(installer.busy(), true)
  assert.equal(reloads, 0)
  assert.equal(close, 1)
  assert.equal(installed + updates, 0)
  installer.dismiss()
  installer.dismiss()
  assert.equal(count("application.redetectEnvironment"), 1)
  assert.equal(installer.busy(), true)
  assert.equal(reloads, 0)
  redetect.resolve(null)
  await settle()
  assert.equal(reloads, 1)
  assert.equal(installer.busy(), false)
  remove()
  reset()
  installer.setup(owner, false)
  installer.cancel()
  installer.cancel()
  assert.equal(count("fixture.brewCancel"), 0)
  backend["terminal.close"] = () => {
    close++
    if (close === 1) throw new Error("cannot close the installer")
    return {...done, code:130, canceled:true}
  }
  open.resolve({id:11})
  await settle()
  assert.equal(count("terminal.write"), 0)
  assert.equal(installer.phase(), "unknown")
  assert.equal(installer.visible(), true)
  assert.equal(installer.busy(), true)
  assert.match(installer.diagnostic(), /cannot close the installer/)
  installer.dismiss()
  await settle()
  assert.equal(installer.visible(), false)
  assert.equal(installer.busy(), false)
  assert.equal(reloads, 1)
  assert.equal(close, 2)
  read.resolve({...done, code:130, canceled:true})
  await settle()
  assert.equal(close, 2)
  assert.equal(installer.visible(), false)
  console.log("Passed shared Homebrew setup ownership, explicit recheck and canceled admission")
}
