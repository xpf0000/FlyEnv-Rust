import { expect, test } from "nsh/test"
import { createSkillState, type SkillClient } from "../../src/modules/AiCli/SkillState"

const entry = { id: "one", name: "review", description: "", builtin: false, located: true }
const document = { text: "initial", revision: "first", missing: false, editable: true }

function create(specific: (op: string, body: unknown) => Promise<unknown>, prepare?: () => Promise<boolean>) {
  return createSkillState({ specific } as SkillClient, () => true, prepare)
}

test("Skills prepares Antigravity once without Finder, refreshes and ignores missing locations", async () => {
  const calls: string[] = []
  const model = create(async (op) => {
    calls.push(op)
    return op === "listSkills" ? [entry] : true
  }, async () => { calls.push("prepare"); return true })
  expect(model.ready()).toBe(false)
  const first = model.refresh()
  await model.refresh()
  await first
  expect(model.ready()).toBe(true)
  await model.refresh()
  expect(calls.join(",")).toBe("prepare,listSkills,listSkills")
  expect(model.rows()[0].name).toBe("review")
  await model.locate()
  await model.locate({ ...entry, located: false })
  await model.locate(entry)
  await model.locate(entry, true)
  expect(calls.slice(3).join(",")).toBe("openSkillsDir,openSkillDir,revealSkillFile")
})

test("Skills keeps edits made during save and remembers mode per client", async () => {
  let resolve!: (next: string) => void
  const saves: string[] = []
  const model = create(async (op, body) => {
    if (op === "readSkill") return document
    saves.push(JSON.stringify(body))
    return new Promise<string>(done => { resolve = done })
  })
  expect(model.mode()).toBe("both")
  await model.view(entry)
  await model.save()
  expect(saves.length).toBe(0)
  model.mode.set("preview")
  model.text.set("one")
  const first = model.save()
  await model.save()
  model.close()
  expect(model.item()?.id).toBe("one")
  expect(saves.length).toBe(1)
  model.text.set("two")
  resolve("next")
  await first
  expect(model.dirty()).toBe(true)
  const second = model.save()
  expect(saves[1]).toBe(JSON.stringify({ id: entry.id, text: "two", revision: "next" }))
  resolve("last")
  await second
  expect(model.dirty()).toBe(false)
  model.close()
  await model.view({ ...entry, builtin: true })
  expect(model.mode()).toBe("preview")
  expect(model.writable()).toBe(false)
  model.text.set("forbidden")
  await model.save()
  expect(saves.length).toBe(2)
})

test("Skills ignores closed reads and prohibits missing and failed writes", async () => {
  let release!: () => void
  let count = 0
  const model = create(async () => {
    if (++count === 1) return new Promise(done => { release = () => done(document) })
    if (count === 2) return { ...document, missing: true }
    throw new Error("private")
  })
  const stale = model.view(entry)
  model.close()
  await model.view(entry)
  release()
  await stale
  expect(model.text().startsWith("# ")).toBe(true)
  expect(model.writable()).toBe(false)
  model.close()
  await model.view(entry)
  expect(model.text().includes("private")).toBe(false)
  expect(model.writable()).toBe(false)
  await model.save()
  expect(count).toBe(3)
})
