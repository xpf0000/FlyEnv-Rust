import { expect, open, test } from "nsh/test"

test("registered columns, empty result and installation folder errors", async () => {
  const app = await open("./ServiceTableProbe.tsx", { platform: "macos", width: 1080, height: 640 })
  await app.waitUntil(() => app.texts().some((v) => v.includes("Fixture")))
  for (const caption of ["Env", "Alias", "Service", "Remark"])
    expect(app.texts()).not.toContain(caption)
  await app.press("id:service-refresh")
  const version = "id:service-version-%2Ffixture%2Fbin%2Ftool"
  const row = "id:select-%2Ffixture%2Fbin%2Ftool"
  await app.waitFor(version)
  expect(app.layout(version)?.height).toBeLessThan(24)
  expect(app.accessibility(row)?.label).toContain("RELEASE.2026-04-17T00-00-00Z")
  const target = "id:open-installation-%2Ffixture%2Fbin%2Ftool"
  await app.press(target)
  await app.waitUntil(() =>
    app.texts().some((text) => text.includes("Folder temporarily unavailable")),
  )
  await app.press(target)
  await app.waitFor('text:state [[],"/fixture/bin/tool"]')
  await app.setViewport(800, 600)
  expect(app.layout(version)?.height).toBeLessThan(24)
  await app.press("id:details-%2Ffixture%2Fbin%2Ftool")
  await app.waitUntil(() => app.texts().includes("/fixture/bin/tool"))
})

test("directory registration persists each change and only refreshes on close", async () => {
  const app = await open("./ServiceTableProbe.tsx", { platform: "macos", width: 920, height: 680 })
  const add = "id:add-scan-directory"
  await app.press("id:service-directories")
  await app.waitFor(add)
  expect(app.count("id:save-scan-directories")).toBe(0)
  await app.press(add)
  expect(app.count("id:replace-scan-directory-0")).toBe(0)
  await app.press(add)
  await app.waitUntil(() => app.texts().some((text) => text.includes("Picker failed")))
  await app.press(add)
  await app.waitUntil(() => app.texts().some((text) => text.includes("Save failed")))
  expect(app.count("id:replace-scan-directory-0")).toBe(0)
  await app.press("id:directory-retry")
  await app.waitFor('text:state [["/fixture/chosen"],""]')
  await app.press("id:replace-scan-directory-0")
  await app.waitFor('text:state [["/fixture/changed"],""]')
  await app.press(add)
  await app.waitFor('text:state [["/fixture/changed","/fixture/changed"],""]')
  await app.press("id:remove-scan-directory-0")
  await app.waitFor('text:state [["/fixture/changed"],""]')
  await app.press("id:remove-scan-directory-0")
  await app.waitFor('text:state [[],""]')
  await app.waitFor("text:refreshes 0")
  await app.keyboard.press("escape")
  await app.waitFor("text:refreshes 1")
  await app.press("id:service-directories")
  await app.press("id:close-scan-directories")
  await app.waitFor("text:refreshes 1")
})

test("PATH directory membership and first command are independent in both layouts", async () => {
  const app = await open("./EnvironmentTableProbe.tsx", { platform: "macos", width: 1080, height: 640 })
  const environment = (folder: string) => "id:environment-%2F" + folder + "%2Ftool"
  await app.waitFor(environment("a"))
  expect(app.accessibility(environment("a"))?.label).toBe("Directory in PATH · First match")
  expect(app.accessibility(environment("b"))?.label).toBe("Directory in PATH")
  expect(app.accessibility(environment("legacy"))?.label).toBe("Add To PATH")
  await app.setViewport(800, 600)
  for (const [folder, summary] of [
    ["a", "Directory in PATH · First match"],
    ["b", "Directory in PATH"],
    ["legacy", "First match"],
  ]) {
    await app.press("id:details-%2F" + folder + "%2Ftool")
    await app.waitUntil(() => app.texts().includes(summary))
    await app.press("text:Close")
  }
})
