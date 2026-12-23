import assert from "node:assert/strict"
import { NginxLifecycle } from "../../src/modules/Nginx/Lifecycle.ts"

const errors = []
const lifecycle = new NginxLifecycle(() => Error("timeout"), e => errors.push(e.message))
const timers = new Set()
const { setTimeout, clearTimeout } = globalThis
globalThis.setTimeout = (fn, ms) => {
  assert.equal(ms, 360000)
  timers.add(fn)
  return fn
}
globalThis.clearTimeout = fn => timers.delete(fn)
const expire = () => {
  assert.equal(timers.size, 1)
  for (const fn of timers) fn()
}

try {
  let stop, start, applied = 0
  const action = lifecycle.wrap(async kind => {
    if (kind === "stop") return new Promise(resolve => { stop = resolve })
    const result = await lifecycle.guard(new Promise(resolve => { start = resolve }))
    applied++
    return result
  })
  const stopping = action("stop")
  const queued = action("start")
  assert.equal(queued, action("start"))
  assert.equal(start, undefined)
  expire()
  assert.equal(await queued, false)
  stop(true)
  assert.equal(await stopping, true)
  assert.equal(start, undefined)
  const attempt = action("start")
  assert.equal(attempt, action("start"))
  const late = start
  expire()
  assert.equal(await attempt, false)
  const retry = action("start")
  late(true)
  start(true)
  assert.equal(await retry, true)
  assert.equal(applied, 1)
  const canceled = action("start")
  lifecycle.reset()
  start(true)
  assert.equal(await canceled, false)
  assert.deepEqual(errors, ["timeout", "timeout"])
  const prior = action("stop")
  const next = action("start")
  stop(false)
  assert.equal(await prior, false)
  assert.equal(await next, false)
  assert.equal(applied, 1)
  assert.equal(timers.size, 0)
} finally {
  Object.assign(globalThis, {setTimeout, clearTimeout})
}
