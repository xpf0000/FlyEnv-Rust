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
  {id:"plain",isService:false,projectPort:8114,path:"plain"}]
await runs.toggleGroup(projects)
assert.deepEqual(stops.sort(),["a","b"])
await runs.toggleGroup(projects)
assert.deepEqual(starts.filter(x=>x==="duplicate"||x==="plain"),[])
assert.ok(runs.owned("a")&&runs.owned("b")&&runs.rowError("bad").includes("failed"))
assert.equal(reports.length,1)
active=false;assert.equal(await runs.run("a","stop"),false)
console.log("PASS coalesced per-project action, independent siblings, late status, duplicate ports, partial group failure and disposed owner")
