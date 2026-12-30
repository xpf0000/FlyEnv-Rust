import assert from "node:assert/strict"
import {registerHooks} from "node:module"

const signals = "export const signal=v=>{const f=()=>v;f.set=x=>v=x;return f};export const computed=fn=>fn"
registerHooks({resolve(id,ctx,next) {
  if (id === "nsh") return {url:"data:text/javascript,"+encodeURIComponent(signals),shortCircuit:true}
  return next(id,ctx)
}})
const {createEnvironment,protectedEntry} = await import("../../src/modules/Tools/WindowsEnv/Controller.ts")
const flush = () => new Promise(resolve=>setImmediate(resolve))
const original = ["%SystemRoot%\\system32","","C:\\FlyEnv\\bin","C:\\FlyEnv\\bin","%Missing%",""]
const listing = items => ({rawPath:items.join(";"),
  list:items.map(path=>({path,raw:path,error:path==="%Missing%"}))})
const requests = [], trace = []
function pending(kind,value) {
  const {resolve,reject,promise} = Promise.withResolvers()
  requests.push({kind,value,resolve,reject})
  return promise
}
const owner = createEnvironment({
  list:()=>pending("list"),
  check:path=>pending("check",path),
  update:data=>pending("update",data),
  choose:()=>pending("choose"),
  copy:value=>trace.push(["copy",value]),
  open:async path=>{trace.push(["open",path]);return path.startsWith("C:\\")},
  properties:async()=>{trace.push("properties");return true},
  conflict:()=>trace.push("conflict"),
  invalid:()=>trace.push("invalid"),
  error:e=>trace.push(e.message),
})
const values = () => owner.entries().map(row=>row.path)
const request = kind => {
  const next = requests.shift()
  assert.equal(next?.kind,kind)
  return next
}
const read = owner.refresh()
assert.equal(owner.refresh(),read)
await flush()
request("list").resolve(listing(original))
await read
assert.equal(owner.dirty(),false)
assert.equal(owner.busy(),false)
assert.deepEqual(values(),original)
for (const bad of [{}, {rawPath:"",list:[null]},{rawPath:"",list:[{path:""}]}]) {
  const next = owner.refresh()
  await flush()
  request("list").resolve(bad)
  await next
  assert.deepEqual(values(),original)
  assert.deepEqual(trace.splice(0),["Fail"])
}
assert.equal(protectedEntry("%systemROOT%"),true)
assert.equal(protectedEntry("%SystemRoot%\\SYSTEM32"),true)
assert.equal(protectedEntry("C:\\Windows\\System32"),false)
assert.equal(protectedEntry("%SystemRoot%\\System32\\"),false)
owner.remove(0)
owner.move(0,-1)
owner.move(original.length-1,1)
owner.move(2,1)
assert.equal(owner.dirty(),false)
owner.move(0,1)
assert.equal(owner.dirty(),true)
owner.remove(1)
assert.equal(owner.entries().length,original.length)
owner.remove(0)
assert.deepEqual(values(),[original[0],...original.slice(2)])
owner.cancel()
assert.deepEqual(values(),original)
console.log("PASS duplicate and empty entries, protected literals, invalid reads and reversible changes")

owner.edit(-1)
const folders=owner.choose()
const selection=request("choose")
owner.change("manual")
selection.resolve("stale")
await folders
assert.equal(owner.editing().path,"manual")
const old=owner.submit()
owner.cancelEdit()
owner.edit(1)
const active=owner.submit()
request("check").resolve("old")
await old
assert.equal(owner.checking(),true)
await owner.submit()
assert.equal(requests.length,1)
request("check").resolve("")
await active
assert.deepEqual(trace.splice(0),["invalid"])
assert.equal(owner.editing().index,1)
owner.change("%Env%")
const edit=owner.submit()
request("check").resolve("C:\\Real")
await edit
assert.deepEqual(owner.entries()[1],{path:"%Env%",raw:"C:\\Real",error:false})
assert.equal(owner.editing(),null)
owner.edit(-1)
const choose=owner.choose()
request("choose").resolve("C:\\New")
await choose
const add=owner.submit()
request("check").resolve("C:\\New")
await add
assert.deepEqual(values(),["C:\\New",original[0],"%Env%",...original.slice(2)])
await owner.visit("C:\\New",false)
await owner.visit("%Env%",false)
await owner.visit("C:\\Real",true)
await owner.properties()
assert.deepEqual(trace.splice(0),[["open","C:\\New"],["open","%Env%"],["copy","%Env%"],["copy","echo C:\\Real"],"properties"])
console.log("PASS edit/add order, invalid input, abandoned validations, picker and raw value copy")

const paths=values()
for(const error of [Error("denied"),Error("helperUncertain"),false]) {
  const save=owner.save()
  assert.equal(owner.save(),save)
  assert.equal(owner.refresh(),save)
  owner.remove(0)
  owner.cancel()
  owner.move(0,1)
  await flush()
  const update=request("update")
  assert.deepEqual(update.value,{paths,expectedPath:original.join(";")})
  if (error) update.reject(error)
  else update.resolve(error)
  await save
  assert.equal(requests.length,0)
  assert.deepEqual(values(),paths)
  assert.equal(owner.dirty(),true)
  assert.deepEqual(trace.splice(0),[error.message || "Fail"])
}
const conflict=owner.save()
await flush()
request("update").reject(Error("failed: system_path_changed"))
await flush()
assert.deepEqual(trace.splice(0),["conflict"])
request("list").resolve(listing(["c:\\External",""]))
await conflict
assert.equal(owner.dirty(),false)
owner.remove(1)
const save=owner.save()
await flush()
const updating=request("update")
assert.deepEqual(updating.value,{paths:["c:\\External"],expectedPath:"c:\\External;"})
updating.resolve(true)
await flush()
assert.equal(owner.writing(),true)
assert.equal(owner.reading(),true)
request("list").resolve(listing(["c:\\External"]))
await save
assert.equal(owner.busy(),false)
assert.equal(owner.dirty(),false)
owner.edit(-1)
const disposed=owner.submit()
owner.dispose()
request("check").resolve("late")
await disposed
await owner.refresh()
assert.deepEqual(values(),["c:\\External"])
assert.deepEqual(requests,[])
assert.deepEqual(trace,[])
console.log("PASS immutable write snapshot, conflict-only recovery, strict reply, reload and disposal")

const {inWindowsBindings, inWindowsPath, selectingWindowsPath, keepPrevious} =
  await import("../../src/components/ServiceManager/WindowsPath.ts")
const row={bin:"\\\\?\\C:\\APP\\php-cgi.exe",installDir:"C:\\App",phpBin:"C:\\APP\\bin\\php.exe"}
assert.equal(inWindowsBindings(["c:/app/sbin/"],row.bin,row.installDir),true)
assert.equal(selectingWindowsPath(["c:/app/sbin/"],row.bin,row.installDir),false)
assert.equal(selectingWindowsPath(["c:/app/"],row.bin,row.installDir),true)
assert.equal(selectingWindowsPath(["C:\\App\\php-cgi.exe"],row.bin,row.installDir),true)
assert.equal(inWindowsPath(["c:\\app\\bin"],row),true)
assert.equal(inWindowsPath(["c:\\app"],row),false)
assert.equal(inWindowsBindings(["c:\\application"],row.bin,row.installDir),false)
assert.equal(inWindowsBindings(["\\\\host\\share\\bin"],"\\\\?\\UNC\\HOST\\share\\bin\\node.exe"),true)
const receipt={managed:["D:\\New"],refreshError:"read denied"}
assert.deepEqual(keepPrevious({managed:["D:\\Old"],inherited:["E:\\User"]},receipt),{...receipt,inherited:["E:\\User"]})
console.log("PASS installation row selection, CLI location, Windows volume spelling and post-save refresh failure")

const {copyCommand} = await import("../../src/modules/Nodejs/Versions/Copy.ts")
const local={bin:"C:\\App\\nodejs\\v21.0.0\\node.exe"}
assert.equal(copyCommand("default","21.0.0","\\\\?\\c:\\App\\nodejs",local,true),
  'export PATH="C:/App/nodejs/21.0.0/bin:$PATH"')
assert.equal(selectingWindowsPath(["C:\\App\\nodejs\\v21.0.0"],local.bin),true)
assert.equal(copyCommand("default","21.0.0","/opt/nodejs"),'export PATH="/opt/nodejs/v21.0.0/bin:$PATH"')
console.log("PASS Node FlyEnv copied text and live selection use their distinct original paths")
