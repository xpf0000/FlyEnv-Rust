import { expect, test } from "nsh/test"
import type { ModuleDefinition } from "../../src/core/AppModules"
import { createExitHandler } from "../../src/app/Lifecycle"

const module = (hooks: Partial<ModuleDefinition>): ModuleDefinition => ({
  typeFlag: "fixture",
  label: { en: "Fixture", zh: "测试" },
  moduleType: "other",
  icon: "module",
  asideIndex: 0,
  isService: false,
  ...hooks,
})
test("two concurrent exit gestures share one confirmation and cancellation keeps services alive", async () => {
  const events: string[] = []
  let resolve!: (allow: boolean) => void
  const item = module({
    dirty: () => true,
    stopForExit: async () => {
      events.push("stop")
      return true
    },
  })
  const exit = createExitHandler(
    () => [item],
    (dirty) => {
      events.push("confirm:" + dirty)
      return new Promise<boolean>((done) => {
        resolve = done
      })
    },
    async () => {
      events.push("quit")
    },
    (err) => {
      throw err
    },
  )
  const first = exit()
  expect(exit()).toBe(first)
  resolve(false)
  await first
  expect(events).toEqual(["confirm:true"])
  const second = exit()
  resolve(true)
  await second
  expect(events).toEqual(["confirm:true", "confirm:true", "stop", "quit"])
})
test("a module that cannot stop keeps the app open", async () => {
  const events: string[] = []
  const exit = createExitHandler(
    () => [module({ stopForExit: async () => false })],
    async () => true,
    async () => {
      events.push("quit")
    },
    (err) => {
      throw err
    },
  )
  await exit()
  expect(events).toEqual([])
})
