// Node 24. Deterministic clock, native reads resolved in arbitrary order.
import assert from "node:assert/strict"
import {registerHooks} from "node:module"
registerHooks({resolve(name, context, next) {
  if (name !== "nsh") return next(name, context)
  const shim = "export function signal(value){const s=()=>value;s.set=v=>value=v;s.update=f=>value=f(value);return s}"
  return {shortCircuit:true,url:"data:text/javascript,"+encodeURIComponent(shim)}
}})
const {CommandStore} = await import("../../src/components/ServiceManager/CommandEnvironment.ts")
const settle = () => new Promise(resolve => setImmediate(resolve))
const timers = new Map()
let now = 1, clock = 0
Date.now = () => now
globalThis.setTimeout = (run, delay) => {
  assert.equal(delay, 20_000)
  timers.set(++clock, run)
  return clock
}
globalThis.clearTimeout = id => timers.delete(id)
const reads = []
const store = new CommandStore(() => {
  const gate = Promise.withResolvers()
  reads.push(gate)
  return gate.promise
})
const sample = revision => ({revision, isolated:true, managed:[], aliases:[], failures:[], completed:[], refreshError:null})
const first = store.load()
for (let i=0;i<8;i++) assert.equal(store.load(),first)
await settle()
assert.equal(reads.length,1)
reads.shift().resolve(sample("a"))
await first
assert.equal(timers.size,0)
now += 59_999
await store.load()
assert.equal(reads.length,0)
now++
const expired = store.load()
await settle()
assert.equal(reads.length,1)
const late = reads.shift()
for (const run of timers.values()) run()
await assert.rejects(expired,/timeout/)
assert.equal(timers.size,0)
const retry = store.load()
await settle()
reads.shift().resolve(sample("b"))
await retry
late.resolve(sample("late"))
await settle()
assert.equal(store.state().revision,"b")
now += 60_000
const failure = store.load()
await settle()
reads.shift().reject(Error("read failed"))
await assert.rejects(failure,/read failed/)
assert.equal(store.state().revision,"b")
assert.equal(store.unavailable(),true)
const beforeWrite = store.load()
await settle()
const stale = reads.shift()
const entered = []
const pending = Promise.withResolvers()
const firstWrite = store.change("one", async previous => {
  entered.push(previous.revision)
  return pending.promise
})
assert.equal(await store.change("one",()=>assert.fail("duplicated write")),null)
const secondWrite = store.change("two",async previous => {
  entered.push(previous.revision)
  return {...sample("d"),refreshError:"saved but offline"}
})
await settle()
assert.deepEqual(entered,["b"])
assert.deepEqual(store.pending(),["one","two"])
pending.resolve({...sample("c"),failures:[".bashrc"]})
await Promise.all([firstWrite,secondWrite,beforeWrite])
stale.resolve(sample("old"))
await settle()
assert.deepEqual(entered,["b","c"])
assert.equal(store.state().revision,"d")
assert.equal(store.state().refreshError,"saved but offline")
assert.deepEqual(store.pending(),[])
assert.equal(timers.size,0)
await assert.rejects(store.change("one",()=>{throw Error("write failed")}),/write failed/)
assert.deepEqual(store.pending(),[])
assert.equal(await store.change("one",async()=>null),null)
assert.equal(store.state().revision,"d")
assert.equal(store.unavailable(),false)
store.savedWithoutProfile()
assert.equal(store.state(),null)
assert.equal(store.repairNeeded(),true)
const reload=store.load()
await settle()
reads.shift().resolve({...sample("reopen"),failures:[".bashrc"],completed:[".zshrc"]})
await reload
assert.equal(store.repairNeeded(),true)
assert.deepEqual(store.state().completed,[".zshrc"])
assert.deepEqual(store.state().failures,[".bashrc"])
await store.change("",async previous=>sample(previous.revision))
assert.equal(store.repairNeeded(),false)
let calls = 0
const sync = new CommandStore(() => {
  if (++calls === 1) throw Error("send failed")
  return Promise.resolve(sample("e"))
})
await assert.rejects(sync.load(),/send failed/)
await sync.load()
assert.equal(sync.state().revision,"e")
assert.equal(timers.size,0)
console.log("PASS command reads coalesce, cool down only on success, release on timeout and failure, and never supersede writes")

const aliasRows=[{id:"0a4b1cc9",name:"php84",path:"alias/php84.bat",bin:"php-cgi.exe"}]
const snapshots=[
  {...sample("one"),inherited:["first"]},
  {...sample("two"),aliases:aliasRows,inherited:[],refreshError:"unavailable"},
  {...sample("three"),aliases:aliasRows,inherited:["second"]},
]
const win=new CommandStore(async()=>snapshots.shift())
await win.load()
win.invalidate()
await win.load()
assert.deepEqual(win.state().aliases,aliasRows)
assert.deepEqual(win.state().inherited,["first"])
assert.equal(win.unavailable(),true)
await win.load()
assert.equal(win.unavailable(),false)
assert.deepEqual(win.state().inherited,["second"])
assert.equal(timers.size,0)
console.log("PASS Windows aliases survive machine PATH failures with immediate retry")

const updated = {...sample("saved"), inherited:[], managed:["new"], aliases:aliasRows, refreshError:"read blocked"}
const receipt = await win.change("new", async()=>updated)
assert.equal(receipt.revision,"saved")
assert.equal(win.state().revision,"saved")
assert.deepEqual(win.state().managed,["new"])
assert.deepEqual(win.state().inherited,["second"])
assert.equal(win.unavailable(),true)
snapshots.push({...sample("checked"),managed:["new"],inherited:["third"]})
await win.load()
assert.equal(snapshots.length,0)
assert.deepEqual(win.state().inherited,["third"])
assert.equal(win.unavailable(),false)
assert.equal(timers.size,0)
console.log("PASS successful Windows write survives refresh failure and retries the read without replay")
