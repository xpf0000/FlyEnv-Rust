import { expect, test } from "nsh/test"
import { createSkills } from "../../src/modules/Hermes/SkillState"
import { menuItems, pageLinks } from "../../src/modules/Hermes/SkillRows"
import type { HermesState } from "../../src/modules/Hermes/State"

const row = { name: "review", category: "development", source: "hub", trust: "community", enabled: true }
function create(specific: (op: string, args: any) => Promise<unknown>) {
  return createSkills({ client: { specific }, current: () => true } as unknown as HermesState)
}

test("Hermes limits builtin operations and hides the toggle for unreadable YAML", () => {
  expect(menuItems({ ...row, source: "builtin" }).join()).toBe("view,reset,disable")
  expect(menuItems({ ...row, enabled: null }).join()).toBe("view,update,uninstall,reset")
  expect(menuItems({ ...row, enabled: false }).join()).toBe("view,update,uninstall,reset,enable")
  expect(menuItems({ name: "test", trust: "", description: "", source: "", num: 1 }).join()).toBe("inspect,install")
})

test("Hermes keeps the first and last page and provides jumping controls", () => {
  expect(pageLinks(1, 3).join()).toBe("1,2,3")
  expect(pageLinks(1, 12).join()).toBe("1,2,3,4,5,6,-2,12")
  expect(pageLinks(6, 12).join()).toBe("1,-1,4,5,6,7,8,-2,12")
  expect(pageLinks(12, 12).join()).toBe("1,-1,7,8,9,10,11,12")
})

test("Hermes keeps missing and unreadable documents visible but never saves the placeholder", async () => {
  const requests: string[] = []
  const model = create(async op => {
    requests.push(op)
    if (requests.length > 1) throw Error("denied")
    return { missing: true, editable: true }
  })
  for (const text of ["# SKILL.md not found", "# Error loading file"]) {
    await model.view(row)
    expect(model.text()).toBe(text)
    expect(model.item()?.name).toBe("review")
    expect(model.writable()).toBe(false)
    expect(model.dirty()).toBe(false)
    model.text.set("edit")
    await model.save()
    model.close()
  }
  expect(requests.join()).toBe("readSkill,readSkill")
})

test("Hermes keeps cached sources separate and ignores an older result after search", async () => {
  let release!: (value: unknown) => void
  const model = create(async (_, args) => {
    if (!args.query && args.source === "all") return new Promise(resolve => { release = resolve })
    return { currentPage: 1, total: 1, totalPages: 1, list: [{ name: args.query || args.source }] }
  })
  model.search.set("WRITING")
  model.choose("all")
  expect(model.search()).toBe("")
  await model.browse(1, "review")
  release({ list: [{ name: "stale" }] })
  await Promise.resolve()
  await Promise.resolve()
  expect(model.online().page().list[0].name).toBe("review")
  model.choose("official")
  await Promise.resolve()
  expect(model.online().page().list[0].name).toBe("official")
})

test("Hermes ignores late skill reads and saves only against the last successful revision", async () => {
  let finish!: (value: unknown) => void
  const revisions: string[] = []
  const model = create(async (op, args) => {
    if (op === "saveSkill") { revisions.push(args.revision); return "saved" }
    if (args.name === "review") return new Promise(resolve => { finish = resolve })
    return { text: "new", editable: true, revision: "latest", missing: false }
  })
  const first = model.view(row)
  model.close()
  await model.view({ ...row, name: "another" })
  finish({ text: "stale", revision: "old" })
  await first
  expect(model.text()).toBe("new")
  for (const version of ["edit", "changed"]) {
    model.text.set(version)
    await model.save()
    expect(model.dirty()).toBe(false)
  }
  expect(revisions.join()).toBe("latest,saved")
})
