// Only the signal and the transport are fixtures. Exercise the production store
// with deliberately reversed replies that aren't deterministic on AppKit.
import assert from "node:assert/strict"
import { registerHooks } from "node:module"
import { setImmediate as flush } from "node:timers/promises"

const hooks = registerHooks({
  resolve(name, context, next) {
    if (name !== "nsh") return next(name, context)
    const signal = "export function signal(v){const get=()=>v; get.set=x=>{v=x}; return get}"
    return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(signal) }
  },
})
const { createJwtStore } = await import("../../src/modules/Tools/JwtStore.ts")
hooks.deregister()

const jobs = []
const store = createJwtStore({
  specific(operation, args) {
    const job = Promise.withResolvers()
    jobs.push({ ...job, operation, args })
    return job.promise
  },
})
const { encode, decode, create, verify, transfer } = store
encode.secret.set("fixture")
create()
const first = transfer()
encode.secret.set("next")
create()
jobs[2].resolve({ text: "second.value.sig" })
jobs[1].resolve({ text: "first.value.sig" })
jobs[0].resolve({ text: "late.default.sig" })
await flush()
assert.equal(encode.token(), "second.value.sig")
assert.equal(decode.token(), "first.value.sig")
assert.equal(decode.secret(), "fixture")
assert.equal(jobs[3].args.header, "first")
jobs[3].resolve({ header: '{"alg":"HS512"}', payload: "{}" })
await flush()
assert.equal(jobs[4].args.algorithm, "HS512")
decode.token.set("bad")
await verify()
jobs[4].resolve({ text: "first.value.sig" })
await first
assert.equal(store.verified(), false)
assert.equal(decode.header(), "")
assert.match(decode.error(), /must contain/)
encode.payload.set("{}")
create()
encode.payload.set("[]")
create()
const copy = transfer()
jobs[5].resolve({ text: "valid.old.sig" })
await flush()
assert.equal(decode.token(), "valid.old.sig")
assert.equal(encode.error(), "Invalid JSON object")
decode.token.set("")
await verify()
jobs[6].resolve({ header: '{"alg":"HS256"}', payload: "{}" })
await copy
assert.equal(decode.algorithm(), "HS512")
assert.equal(jobs.length, 7)
console.log("JWT snapshot transfer and reversed reads/signatures passed")
