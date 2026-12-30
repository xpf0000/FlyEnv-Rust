import assert from "node:assert/strict"
import { registerHooks } from "node:module"

const fake = 'export const signal = initial => {let value=initial; const read=()=>value; read.set=v=>{value=v};read.update=f=>{value=f(value)};return read}'
registerHooks({resolve(specifier, context, next) {
  if (specifier === "nsh") return {url:"data:text/javascript,"+encodeURIComponent(fake),shortCircuit:true}
  return next(specifier.endsWith("/ProcessRuns") ? specifier + ".ts" : specifier, context)
}})
const { ProjectRuns }=await import("../../src/components/LanguageProjects/ProjectRuns.ts")
const state=(id,generation,pid)=>({id,generation,pid,state:pid ? "running":"stopped",error:null})
const turn=()=>new Promise(resolve=>setImmediate(resolve))
let active=true, reread, startup
let server=[state("a",0,null),state("b",0,null)]
const starts=[],stops=[],reports=[]
const runs=new ProjectRuns({
  statuses:async()=>{const copy=[...server]; if(reread) await reread; return copy},
  start:async id=>{
    starts.push(id)
    if(id==="a" && startup) await startup
    if(id==="bad") throw Error("private failed")
    if(id==="second") throw Error("second failed")
    const result=state(id,1,id==="a"?3001:3002)
    server=[...server.filter(x=>x.id!==id),result];return result
  },
  stop:async id=>{
    stops.push(id);const result=state(id,2,null)
    server=[...server.filter(x=>x.id!==id),result];return result
  },
},()=>active,e=>reports.push(e))
assert.equal(await runs.refresh(),true)
let resolveRead
reread=new Promise(resolve=>{resolveRead=resolve})
const late=runs.refresh()
let release
startup=new Promise(resolve=>{release=resolve})
const pending=runs.run("a","start")
assert.equal(await runs.run("a","start"),false)
assert.equal(await runs.run("b","start"),true)
assert.ok(runs.owned("b"))
release();await pending
reread=undefined;resolveRead();await late;await turn()
assert.ok(runs.owned("a")&&runs.owned("b"),"stale pre-action status replaced a current child")
const projects=[{id:"a",isService:true,projectPort:8111,path:"a"},{id:"b",isService:true,projectPort:8112,path:"b"},
  {id:"duplicate",isService:true,projectPort:8111,path:"duplicate"},{id:"bad",isService:true,projectPort:8113,path:"bad"},
  {id:"second",isService:true,projectPort:8115,path:"second"},
  {id:"plain",isService:false,projectPort:8114,path:"plain"}]
await runs.toggleGroup(projects)
assert.deepEqual(stops.sort(),["a","b"])
await runs.toggleGroup(projects)
assert.deepEqual(starts.filter(x=>x==="duplicate"||x==="plain"),[])
assert.ok(runs.owned("a")&&runs.owned("b")&&runs.rowError("bad").includes("failed"))
assert.deepEqual(reports,["private failed"])
assert.equal(runs.rowError("second"),"second failed")
active=false;assert.equal(await runs.run("a","stop"),false)
console.log("PASS coalesced per-project action, independent siblings, late status, duplicate ports, partial group failure and disposed owner")

const projectPath = "/private/project a"
for (const [result, reason] of [
  [new Error("stop rejected"), "stop rejected"],
  [{...state("a", 2, null), error: "stop failed"}, "stop failed"],
  [{...state("a", 2, 3010), state: "stopped"}, "Project did not stop"],
  [{...state("a", 2, null), state: "stopping"}, "Project did not stop"],
]) {
  const calls = []
  const failed = new ProjectRuns({
    statuses: async () => [state("a", 1, 3010)],
    stop: async (id, path) => {
      calls.push(["stop", id, path])
      if (result instanceof Error) throw result
      return result
    },
    start: async (id, path) => {
      calls.push(["start", id, path])
      return state(id, 3, 3011)
    },
  }, () => true, assert.fail)
  await failed.refresh()
  assert.equal(await failed.run("a", "restart", projectPath), false)
  assert.deepEqual(calls, [["stop", "a", projectPath]])
  assert.equal(failed.rowError("a"), reason)
  assert.equal(failed.pending("a"), undefined)
}

const stopGate = Promise.withResolvers()
const startGate = Promise.withResolvers()
const calls = []
let latest = state("a", 1, 3010)
const restarting = new ProjectRuns({
  statuses: async () => [latest],
  stop: async (id, path) => {
    calls.push(["stop", id, path])
    await stopGate.promise
    latest = state(id, 2, null)
    return latest
  },
  start: async (id, path) => {
    calls.push(["start", id, path])
    await startGate.promise
    latest = state(id, 3, 3011)
    return latest
  },
}, () => true, assert.fail)
await restarting.refresh()
const restart = restarting.run("a", "restart", projectPath)
async function assertBusy() {
  assert.equal(restarting.pending("a"), "restart")
  for (const action of ["restart", "start", "stop"])
    assert.equal(await restarting.run("a", action, projectPath), false)
  assert.equal(await restarting.toggleGroup(projects), false)
}
await assertBusy()
assert.deepEqual(calls, [["stop", "a", projectPath]])
stopGate.resolve()
await turn()
await assertBusy()
assert.deepEqual(calls, [["stop", "a", projectPath], ["start", "a", projectPath]])
startGate.resolve()
assert.equal(await restart, true)
assert.equal(restarting.state("a").pid, 3011)
assert.equal(restarting.pending("a"), undefined)
assert.equal(restarting.groupBusy(), false)
console.log("PASS restart requires a clean stop, retains the project path and blocks reentry through both phases")

let releaseDispatch, sent = 0
const outside = new ProjectRuns({
  statuses: async () => [state("live", 1, 32)],
  start: async () => { throw Error("must not enter normal start during dispatch") },
  stop: async () => state("live", 1, null),
}, () => true, assert.fail, async (id, revision) => {
  assert.equal(id, "idle")
  assert.equal(revision, "stored")
  sent++
  return new Promise(resolve => { releaseDispatch = resolve })
})
await outside.refresh()
assert.equal(await outside.terminal("live", "stored"), undefined)
const dispatched = outside.terminal("idle", "stored")
assert.equal(outside.busy("idle"), true)
assert.equal(await outside.terminal("idle", "stored"), undefined)
assert.equal(await outside.run("idle", "start"), false)
assert.equal(sent, 1)
releaseDispatch(true)
assert.equal(await dispatched, true)
assert.equal(outside.anyDispatch(), false)
assert.equal(outside.owned("idle"), false)
console.log("PASS one-shot Terminal dispatch is exclusive and never implies service ownership")

const requests = [], errors = []
let live = []
const group = new ProjectRuns({
  statuses: async () => live,
  start: async (id, path) => {
    requests.push(["start", id, path])
    if (path !== "/projects/" + id) throw Error("registration changed")
    const row = state(id, 1, 4300 + live.length)
    live = [...live, row]
    return row
  },
  stop: async (id, path) => {
    requests.push(["stop", id, path])
    live = live.filter(item => item.id !== id)
    return state(id, 2, null)
  },
}, () => true, e => errors.push(e))
const project = (id, projectPort) => ({
  id, path: "/projects/" + id, isService: true, projectPort, additionalProjectPorts: [9001],
})
const rows = [project("x", 9000), project("dup", 9000), project("other", 9001),
  project("legacy", 0), project("dirty", 0), {...project("changed", 9002), path:"/old"}]
await group.refresh()
assert.equal(await group.toggleGroup(rows), false)
const chosen = ["x", "other", "legacy", "dirty"]
assert.deepEqual(requests, [...chosen.map(id => ["start", id, "/projects/" + id]), ["start", "changed", "/old"]])
assert.deepEqual(errors, ["registration changed"])
assert.ok(chosen.every(id => group.owned(id)))
live.push(state("dup", 1, 4312))
await turn()
await group.refresh()
requests.length = 0
assert.equal(await group.toggleGroup(rows), true)
assert.deepEqual(requests, ["x","dup","other","legacy","dirty"].map(id => ["stop", id, "/projects/" + id]))
for (const [action, result] of [
  ["start", state("x", 1, -1)],
  ["start", state("x", 1, 1.4)],
  ["start", {...state("x", 1, 4521), error:"failed"}],
  ["stop", state("x", 1, 0)],
  ["stop", {...state("x", 1, 4376), state:"stopped"}],
  ["stop", {...state("x", 1, null), error:"stop failed"}],
]) {
  const run = new ProjectRuns({
    statuses:async () => [],
    [action]:async () => result,
  }, () => true, assert.fail)
  await run.refresh()
  assert.equal(await run.run("x", action, "/projects/x"), false)
}
console.log("PASS group binds saved paths, ignores extra and invalid port collisions, stops all owners and validates PID receipts")

let current = true
const waiting = Promise.withResolvers()
const manual = new ProjectRuns({
  statuses: async () => [],
  start: async () => waiting.promise,
  stop: async () => state("x", 2, null),
}, () => current, assert.fail)
await manual.refresh()
const operation = manual.runFromRow("x", "start", "/projects/x", assert.fail)
current = false
waiting.resolve(state("x", 1, 4362))
await operation
console.log("PASS disposed module ignores late row feedback")

// LanguageProjects/ASide.vue records a primary port only when dispatching
// a stopped row. The native wire uses zero for malformed legacy values.
// It does not identify a port and must not hide another invalid project.
const attempts = []
const aside = new ProjectRuns({
  statuses: async () => [state("started", 1, 8123)],
  start: async id => {
    attempts.push(id)
    return state(id, 1, 8123 + attempts.length)
  },
  stop: async id => state(id, 2, null),
}, () => true, error => assert.fail(error), undefined, true)
await aside.refresh()
assert.equal(await aside.runGroup([
  project("started", 9000), project("next", 9000), project("duplicate", 9000),
  project("firstLegacy", 0), project("secondLegacy", 0),
  { ...project("scratch", 9001), isService: false }, project("last", 9001),
], "start"), true)
assert.deepEqual(attempts, ["next", "firstLegacy", "secondLegacy", "last"])
console.log("PASS aside dispatch deduplicates only newly started projects by first primary port")

// A save can have stopped the previous owner while the UI still shows
// its PID. Only a fresh saved revision with an explicit terminal receipt
// permits the user-initiated restart. No background start is allowed.
let savedState = state("a", 1, 910)
const editCalls = []
const edits = new ProjectRuns({
  statuses: async () => [savedState],
  start: async () => assert.fail("sudo must not be sent to the foreground runner"),
  stop: async () => assert.fail("the save already stopped the owner"),
}, () => true, assert.fail, async (id, revision) => {
  editCalls.push([id, revision])
  if (revision === "stale") throw Error("conflict")
  if (revision === "verified") savedState = state(id, 5, 912)
  return true
})
await edits.refresh()
const sudo = { ...project("a", 9010), isSudo: true }
const receipt = { items: [sudo], revision: "new", terminalRestart: "a" }
assert.equal(await edits.terminalAfterSave(sudo, {...receipt, terminalRestart:undefined}), undefined)
assert.equal(await edits.terminalAfterSave(sudo, {...receipt, terminalRestart:"b"}), undefined)
assert.equal(await edits.terminalAfterSave({...sudo, isSudo:false}, receipt), undefined)
assert.equal(await edits.terminalAfterSave(sudo, {...receipt, items:[]}), undefined)
assert.deepEqual(editCalls, [])
savedState = state("a", 2, null)
assert.equal(await edits.terminalAfterSave(sudo, receipt), "dispatched")
assert.equal(edits.owned("a"), false)
await assert.rejects(edits.terminalAfterSave(sudo, {...receipt, revision:"stale"}), /conflict/)
assert.equal(edits.anyDispatch(), false)
assert.equal(await edits.terminalAfterSave(sudo, {...receipt, revision:"verified"}), "running")
assert.equal(edits.state("a").pid, 912)
assert.deepEqual(editCalls,[["a","new"],["a","stale"],["a","verified"]])
console.log("PASS explicit sudo edit receipt, stale PID refresh, rejected revisions, and verified vs dispatched")
