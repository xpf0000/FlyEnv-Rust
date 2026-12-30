import assert from "node:assert/strict"
import {registerHooks} from "node:module"

const signal = "export const signal=v=>{const f=()=>v; f.set=x=>v=x; f.update=fn=>v=fn(v);return f}"
const inline = code => ({url:"data:text/javascript," + encodeURIComponent(code),shortCircuit:true})
registerHooks({
  resolve(id,ctx,next) {
    if (id === "nsh") return inline(signal)
    if (id === "../../../bridge") return inline("export class BackendError extends Error {}")
    if (["../../../lang", "../../lang/index"].includes(id)) return inline("export const t=key=>key")
    if (id === "../../../components/Terminal/Session") return next(id + ".ts",ctx)
    return next(id,ctx)
  },
})
const {createPortController, portSuggestions, portRows, selectProcesses} =
  await import("../../src/modules/Tools/PortKill/Controller.ts")
const {createSudoKill} = await import("../../src/modules/Tools/PortKill/Sudo.ts")
const flush = () => new Promise(resolve => setImmediate(resolve))
const row = (pid,ppid = 1) => ({pid,ppid,command:"mock",user:"me"})
const rows = [row(21),row(22,21),row(23,22),row(24,21),row(25)]
assert.deepEqual(portRows(rows, [22]).map(r=>r.item.pid), [21,22,24,25])
assert.deepEqual(portRows(rows, [21]).map(r=>r.item.pid), [21,25])
assert.deepEqual(selectProcesses(rows, [], 21, true), {selected:[21,22,23,24],mixed:[]})
assert.deepEqual(selectProcesses(rows, [], 23, true), {selected:[23,22], mixed:[21]})
assert.deepEqual(selectProcesses(rows,[21,22,23,24],23,false), {selected:[24],mixed:[21]})
assert.deepEqual(selectProcesses(rows,[21,22,23,24],null,true).selected,[21,22,23,24,25])
assert.deepEqual(portSuggestions(["80","8080","http","8081"],"8080"),["80","8080"])
assert.deepEqual(portSuggestions(["http","HTTPd"],"HTTP"),["http","HTTPd"])
console.log("PASS exact PID trees, cascade and partial selection, bidirectional suggestions")

const calls = [], history = [], warnings = []
const api = createPortController({
  query: value => new Promise((resolve,reject) => calls.push({value,resolve,reject})),
  stop: (stop,sudo) => new Promise((resolve,reject) => calls.push({stop,sudo,resolve,reject})),
  history: async value => { history.push(value); return ["10","21"] },
  success: () => warnings.push("success"),
  empty: () => warnings.push("empty"),
  error: error => warnings.push(error.message),
})
api.init()
api.init()
const read = api.search("21")
assert.equal(api.search("21"),read)
api.search("22")
api.search("23")
assert.equal(calls.length,1)
calls.shift().reject(Error("stale"))
await flush()
assert.equal(calls[0].value,"23")
calls.shift().resolve({id:2,rows:[...rows,rows[0]]})
await read
assert.equal(api.querying(),false)
assert.equal(api.error(),"")
assert.deepEqual(warnings,[])
assert.equal(history.filter(value=>value===undefined).length,1)
assert.deepEqual(api.history(),["23","22","21","10"])
assert.deepEqual(api.rows(),rows)
const clear = api.search("24")
api.search("")
calls.shift().resolve({id:3,rows})
await clear
assert.equal(api.last(),"")
assert.deepEqual(api.rows(),[])
const invalid = api.search("1")
calls.shift().resolve({id:4,rows:null})
await invalid
assert.deepEqual(warnings.splice(0),["Invalid process query response"])
assert.equal(api.rows().length,0)
const again = api.search("2")
calls.shift().resolve({id:5,rows})
await again
api.select(22,true)
const snapshot = api.selection(false,true)
api.select(null,false)
const stopping = snapshot()
assert.equal(api.selection(true,false)(),stopping)
await flush()
assert.deepEqual(calls[0].stop,{id:5,confirmed:true,pids:[22,23]})
assert.equal(calls[0].sudo,true)
calls.shift().resolve(1)
await stopping
assert.deepEqual(warnings.splice(0),["Invalid process stop response"])
assert.equal(calls.length,0)
const stopAll = api.selection(true,false)()
await flush()
assert.deepEqual(calls[0].stop.pids,[21,22,23,24,25])
assert.equal(calls[0].sudo,false)
const next = api.search("5")
calls.shift().resolve(true)
await flush()
assert.deepEqual(warnings,["success"])
calls.shift().resolve({id:6,rows:[]})
await flush()
assert.equal(calls[0].value,"5")
calls.shift().reject(Error("reload unavailable"))
await Promise.all([stopAll,next])
assert.equal(api.killing(),false)
assert.deepEqual(warnings.splice(0),["success","reload unavailable"])
const empty = api.search("99")
calls.shift().resolve({id:7,rows:[]})
await empty
assert.deepEqual(warnings.splice(0),["empty"])
for(let i=1;i<=11;i++) {
  const searching=api.search(String(i))
  calls.shift().resolve({id:8+i,rows})
  await searching
}
assert.deepEqual(api.history(),["11","10","9","8","7","6","5","4","3","2"])
console.log("PASS latest search, single-flight, fixed selection, strict stop, fresh query and independent errors")

for(const scenario of ["ok","cancel","late","failed","drop-open","drop-close"]) {
  const events=[]
  const opened=Promise.withResolvers()
  const pending=Promise.withResolvers()
  const request={id:1,pids:[22,23,22],confirmed:true}
  const session=createSudoKill({
    warn: text=>events.push(text),
    async open(stop,options) {
      assert.deepEqual(stop.pids,[22,23])
      events.push(options.resumeOnly?"resume":"open")
      if(scenario==="drop-open"&&!options.resumeOnly) throw Error("lost")
      if(scenario==="late") await opened.promise
      return {id:8,pid:9,resumed:options.resumeOnly}
    },
    channel:{
      resize:async()=>{},write:async()=>{},
      read:async()=>{
        if(scenario==="cancel") await pending.promise
        return {finished:true,code:scenario==="failed"?1:0,canceled:false,data:"",next:0,more:false}
      },
      close:async()=>{
        events.push("close")
        if(scenario==="drop-close") throw Error("close failed")
        return {finished:true,code:0,canceled:false}
      },
    },
  })
  await assert.rejects(session.run({...request,pids:[1,0]}),/No valid/)
  assert.deepEqual(events.splice(0),["Invalid PID: 1","Invalid PID: 0"])
  const run=session.run(request)
  assert.equal(session.run({...request,pids:[23,22]}),run)
  await assert.rejects(session.run({...request,pids:[24]}),/already running/)
  session.attach({write: value=>events.push(value.includes("success")?"green":"error"),focus(){},reset(){}})
  await flush()
  const canceled=["late","cancel"].includes(scenario)
  const result = canceled ? assert.rejects(run,/cancel/) : scenario==="failed" ? assert.rejects(run,/terminalExit/) : run
  assert.equal(session.finished(),!canceled)
  const close=session.close()
  assert.equal(session.close(),close)
  pending.resolve()
  opened.resolve()
  await close
  await result
  assert.equal(session.visible(),false)
  assert.equal(events.filter(value=>value==="open").length,1)
  assert.equal(events.includes("resume"),scenario==="drop-open")
  assert.equal(events.filter(value=>value==="close").length,1)
  assert.equal(events.includes("green"),!canceled&&scenario!=="failed")
  assert.equal(events.includes("close failed"),scenario==="drop-close")
}
console.log("PASS sudo cancellation before/during PTY initialization, lost replies, completion and close")

{
  const owner = createPortController({
    query:async port=>({id:1,rows:port==="1"?rows:[row(21,22),row(22,21)]}),
    history:async()=>[],stop:async()=>assert.fail("unexpected dispatch"),
    success:assert.fail,empty:assert.fail,error:assert.fail,
  })
  await owner.search("1")
  owner.collapsed.set([21])
  owner.select(21,true)
  assert.equal(owner.hasRows(),true)
  owner.enter()
  assert.deepEqual(owner.collapsed(),[])
  assert.deepEqual(owner.selected(),[])
  assert.equal(owner.last(),"1")
  assert.deepEqual(owner.rows(),rows)
  await owner.search("2")
  assert.equal(owner.hasRows(),false)
  assert.deepEqual(portRows(owner.rows(),[]),[])
  console.log("PASS default-expand-all on re-entry and no root row in a circular process list")
}
