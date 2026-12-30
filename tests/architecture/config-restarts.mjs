// Run the module-owned scheduler with deterministic bridge replies and virtual time.
import assert from "node:assert/strict"
import { test } from "node:test"
import { ConfigRestarts } from "../../src/core/Module/ConfigRestarts.ts"

function fixture(t) {
  t.mock.timers.enable({ apis: ["setTimeout"] })
  const state = { state: "running", bin: "/tested", pid: 30, generation: 1, error: null }
  const pending = []
  const errors = []
  const owner = {
    status: () => state, selected: () => state.bin, available: () => true, busy: () => false,
    restart: (bin, generation) => new Promise((resolve, reject) => pending.push({ bin, generation, resolve, reject })),
    activity: () => {}, observe: next => Object.assign(state, next), fail: error => errors.push(error),
  }
  return { owner, state, pending, errors, scheduler: new ConfigRestarts(owner) }
}
const settle = () => new Promise(resolve => setImmediate(resolve))

test("committed writes debounce, including a write made while applying the predecessor", async t => {
  const { state, scheduler, pending } = fixture(t)
  const first = scheduler.capture()
  first()
  t.mock.timers.tick(700)
  scheduler.capture()()
  t.mock.timers.tick(799)
  assert.equal(pending.length, 0)
  t.mock.timers.tick(1)
  assert.equal(pending[0].generation, 1)
  scheduler.capture()()
  t.mock.timers.tick(900)
  assert.equal(pending.length, 1)
  pending[0].resolve({ ...state, generation: 3, pid: 32 })
  await settle()
  t.mock.timers.tick(800)
  assert.equal(pending[1].generation, 3)
  pending[1].resolve({ ...state, generation: 5, pid: 40 })
  await settle()
  t.mock.timers.tick(4000)
  assert.equal(pending.length, 2)
})

test("cancellation, selection, runtime disposal and stopped services suppress stale writes", t => {
  const { state, scheduler, owner, pending } = fixture(t)
  const lateWrite = scheduler.capture()
  scheduler.cancel()
  lateWrite()
  const other = scheduler.capture()
  owner.selected = () => "/other"
  other()
  assert.equal(scheduler.capture(), undefined)
  owner.selected = () => state.bin
  scheduler.capture()()
  owner.available = () => false
  t.mock.timers.tick(1200)
  assert.deepEqual(pending, [])
  state.state = "stopped"
  owner.available = () => true
  assert.equal(scheduler.capture(), undefined)
})

test("only transient busy retries once and terminal failures surface independently", async t => {
  const { scheduler, pending, errors } = fixture(t)
  scheduler.capture()()
  const busy = { code: "busy" }
  for (let attempt = 0; attempt < 2; attempt++) {
    t.mock.timers.tick(800)
    pending[attempt].reject(busy)
    await settle()
  }
  assert.deepEqual(errors, [busy])
  t.mock.timers.tick(1600)
  assert.equal(pending.length, 2)
  scheduler.capture()()
  t.mock.timers.tick(800)
  pending[2].reject({code:"superseded"})
  await settle()
  t.mock.timers.tick(1600)
  assert.equal(pending.length, 3)
  assert.deepEqual(errors, [busy])
})

test("opted-in restart retries a failed bind once without following a replacement generation", async t => {
  const { owner, scheduler, pending, errors } = fixture(t)
  owner.retryRestart = true
  const listen = { code: "listen" }
  scheduler.capture()()
  for (let i = 0; i < 2; i++) {
    t.mock.timers.tick(800)
    assert.equal(pending[i].generation, 1)
    pending[i].reject(listen)
    await settle()
  }
  t.mock.timers.tick(1600)
  assert.equal(pending.length, 2)
  assert.deepEqual(errors, [listen])
  for (const code of ["superseded", "closed", "closing"]) {
    scheduler.capture()()
    t.mock.timers.tick(800)
    const count = pending.length
    pending.at(-1).reject({ code })
    await settle()
    t.mock.timers.tick(1600)
    assert.equal(pending.length, count)
  }
  scheduler.capture()()
  t.mock.timers.tick(800)
  const count = pending.length
  pending.at(-1).reject(listen)
  await settle()
  scheduler.cancel()
  t.mock.timers.tick(1600)
  assert.equal(pending.length, count)
  assert.deepEqual(errors, [listen])
})

for (const retryRestart of [false, true]) {
  test("a write during a debounced restart shares the next retry, retryRestart=" + retryRestart, async t => {
    const { owner, scheduler, pending, errors } = fixture(t)
    owner.retryRestart = retryRestart
    const failure = { code: retryRestart ? "listen" : "busy" }
    // These are the pre-migration defaults used outside per-save modules.
    for (const editAt of [1, 2]) {
      scheduler.cancel()
      pending.length = errors.length = 0
      scheduler.capture()()
      for (let i = 0; i <= editAt; i++) {
        t.mock.timers.tick(800)
        assert.equal(pending.length, i + 1)
        if (i + 1 === editAt) scheduler.capture()()
        assert.deepEqual(errors, [])
        pending[i].reject(failure)
        await settle()
      }
      t.mock.timers.tick(1600)
      assert.deepEqual(errors, [failure])
      assert.equal(pending.length, editAt + 1)
    }
  })
}
