import { expect, test } from "nsh/test"
import type { TerminalRef } from "nsh/base"
import { MkCertTask } from "../../src/modules/MkCert/Task"

const unexpected = async (): Promise<never> => { throw new Error("Unexpected terminal I/O") }
const channel = { read: unexpected, write: unexpected, resize: unexpected, close: unexpected }
const display = {} as TerminalRef
const settle = async () => { for (let i = 0; i < 16; i++) await Promise.resolve() }

test("Cancel before prepare returns discards the ticket and never starts a process", async () => {
  const calls: string[] = []
  const task = new MkCertTask({
    async specific(op: string) { calls.push(op); return 91 },
  } as unknown as MkCertTask["client"], () => true, channel)
  task.start("/fixture/mkcert", "install", [])
  task.bind(display)
  task.cancel()
  await settle()
  expect(calls.join(",")).toBe("prepare,discard")
  expect(task.phase()).toBe("idle")
})

test("Two lost replies retain the ticket and cancel resumes without another launch", async () => {
  const calls: string[] = []
  let attempts = 0
  const task = new MkCertTask({
    async specific(op: string, args: Record<string, unknown>) {
      calls.push(op)
      if (op === "prepare") return 42
      if (op === "openTerminal") {
        expect(args.ticket).toBe(42)
        expect(args.confirmed).toBe(attempts === 0)
        expect(args.resumeOnly).toBe(attempts > 0)
        if (++attempts <= 2) throw new Error("lost reply")
        return { id: 71, resumed: true, pid: null }
      }
      expect(args.id).toBe(71)
      if (op === "finish") expect(args.cancel).toBe(true)
      return []
    },
  } as unknown as MkCertTask["client"], () => true, channel)
  task.start("/fixture/mkcert", "install", [])
  task.bind(display)
  await settle()
  expect(task.phase()).toBe("disconnected")
  task.cancel()
  await settle()
  expect(calls.join(",")).toBe("prepare,openTerminal,openTerminal,openTerminal,finish,confirm")
  expect(task.phase()).toBe("idle")
})
