import { expect, test } from "nsh/test"
import type { ModuleDefinition } from "../../src/core/AppModules"
import { createExitHandler } from "../../src/app/Lifecycle"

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
