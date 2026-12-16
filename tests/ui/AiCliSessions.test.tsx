import { expect, test } from "nsh/test"
import { createSessions, sessionGroups, setSelection } from "../../src/modules/AiCli/SessionState"
import type { Session } from "../../src/modules/AiCli/Wire"

const rows: Session[] = [
  { id: "one", title: "Changes", workDir: "/demo/project", lastPrompt: "Summary", updatedAt: "" },
  { id: "two", title: "Hello", workDir: "/demo/library", lastPrompt: "", updatedAt: "" },
  { id: "three", title: "Report", workDir: "/demo/project", lastPrompt: "hello", updatedAt: "" },
]

test("Search preserves directory order and select-all leaves hidden sessions alone", () => {
  for (const query of ["CHANGES", "ONE", "/DEMO/PROJ", "SUMMARY"]) {
    expect(sessionGroups(rows, query)[0].rows[0].id).toBe("one")
  }
  const visible = sessionGroups(rows, "HELLO").flatMap(group => group.rows.map(row => row.id))
  expect(visible.join(",")).toBe("three,two")
  const all = setSelection(new Set(["one"]), visible, true)
  expect(all.size).toBe(3)
  expect([...setSelection(all, visible, false)].join(",")).toBe("one")
})

test("An old list cannot restore a partial delete even when the sole refresh fails", async () => {
  let release!: (rows: Session[]) => void
  let calls = 0
  let deleted = ""
  const model = createSessions("codex", {
    current: () => true,
    list: async () => {
      calls++
      if (calls === 1) return rows
      if (calls === 2) return new Promise<Session[]>(resolve => { release = resolve })
      throw new Error("unavailable")
    },
    remove: async ids => {
      deleted = ids.join(",")
      return { deletedIds: ["one"], cleanupFailedIds: [], failedIds: ["two"] }
    },
    launch: async () => {},
  })
  await model.refresh()
  const stale = model.refresh()
  expect(model.refresh() === stale).toBe(true)
  await Promise.resolve()
  const deleting = model.remove(["one", "two", "one"])
  await model.remove(["three"])
  expect(deleted).toBe("one,two")
  release(rows)
  expect(await stale).toBe(false)
  await deleting
  expect(calls).toBe(3)
  expect(model.rows().map(row => row.id).join(",")).toBe("two,three")
  expect(model.inUse()).toBe(false)
  model.dispose()
})

test("Last and new share a directory lock, other directories can still start", async () => {
  let release!: () => void
  const calls: string[] = []
  const model = createSessions("kimi", {
    current: () => true,
    list: async () => [],
    remove: async () => ({ deletedIds: [], cleanupFailedIds: [], failedIds: [] }),
    launch: async request => {
      calls.push(request.mode + " " + request.workDir)
      if (request.mode === "last") {
        await new Promise<void>(resolve => { release = resolve })
        throw new Error("terminal unavailable")
      }
    },
  })
  const last = model.launch({ mode: "last", id: "", workDir: "/demo/project" })
  await model.launch({ mode: "new", id: "", workDir: "/demo/project" })
  await model.launch({ mode: "new", id: "", workDir: "/demo/library" })
  expect(model.opening("/demo/project")).toBe(true)
  expect(calls.join(",")).toBe("last /demo/project,new /demo/library")
  release()
  await last
  expect(model.opening("/demo/project")).toBe(false)
  await model.launch({ mode: "new", id: "", workDir: "/demo/project" })
  expect(calls.length).toBe(3)
  model.dispose()
})
