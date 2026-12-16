import { expect, test } from "nsh/test"
import type { ModuleDefinition } from "../../src/core/AppModules"
import { createExitHandler, waitForShutdown } from "../../src/app/Lifecycle"

function moduleWithDraft(): ModuleDefinition {
  return { typeFlag: "fixture", label: { en: "Fixture", zh: "测试" }, moduleType: "other",
    icon: "module", asideIndex: 0, isService: false, dirty: () => true }
}
test("concurrent exit gestures share confirmation, cancellation preserves running services", async () => {
  const events: string[] = []
  let resolve!: (allow: boolean) => void
  const exit = createExitHandler(
    () => [moduleWithDraft()],
    (dirty) => {
      events.push("confirm:" + dirty)
      return new Promise<boolean>((done) => { resolve = done })
    },
    async () => { events.push("shutdown", "quit") },
    (err) => { throw err },
  )
  const first = exit()
  expect(exit()).toBe(first)
  resolve(false)
  await first
  expect(events).toEqual(["confirm:true"])
  const second = exit()
  resolve(true)
  await second
  expect(events).toEqual(["confirm:true", "confirm:true", "shutdown", "quit"])
})
test("a failed native stop keeps the app open and permits retry", async () => {
  const events: string[] = []
  let failOnce = true
  const exit = createExitHandler(() => [], async () => true, async () => {
    events.push("shutdown")
    if (failOnce) { failOnce = false; throw new Error("pending") }
    events.push("quit")
  }, () => events.push("reported"))
  await exit()
  expect(events).toEqual(["shutdown","reported"])
  await exit()
  expect(events).toEqual(["shutdown","reported","shutdown","quit"])
})

test("a long shutdown rejoins once and never hides a failed stop", async () => {
  let calls = 0
  const pending = { code: "shutdown_unknown" }
  await waitForShutdown(async () => { if (++calls === 1) throw pending })
  expect(calls).toBe(2)
  for (const reason of [pending, { code: "stopTimeout" }]) {
    calls = 0
    let failure: unknown
    try {
      await waitForShutdown(async () => { calls++; throw reason })
    } catch (error) { failure = error }
    expect(failure).toBe(reason)
    expect(calls).toBe(reason === pending ? 2 : 1)
  }
})
