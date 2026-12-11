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
  await app.setViewport(540, 550)
  expect(app.layout(version)?.height).toBeLessThan(24)
  await app.press("id:details-%2Ffixture%2Fbin%2Ftool")
  await app.waitUntil(() => app.texts().includes("/fixture/bin/tool"))
})

test("scan directory selection stages cancellation, retry, replacement and removal", async () => {
  const app = await open("./ServiceTableProbe.tsx", { platform: "macos", width: 920, height: 680 })
  await app.press("id:service-directories")
  await app.press("id:add-scan-directory")
  expect(app.enabled("id:save-scan-directories")).toBe(false)
  await app.press("id:add-scan-directory")
  await app.waitUntil(() => app.texts().some((text) => text.includes("Picker failed")))
  await app.press("id:add-scan-directory")
  await app.waitUntil(() => app.texts().includes("/fixture/chosen"))
  await app.press("text:Change directory")
  await app.waitUntil(() => app.texts().includes("/fixture/changed"))
  await app.press("id:save-scan-directories")
  await app.waitUntil(() => app.texts().some((text) => text.includes("Save failed")))
  await app.press("id:save-scan-directories")
  await app.waitFor('text:state [["/fixture/changed"],""]')
  await app.press("id:service-directories")
  await app.press("text:Remove")
  await app.press("text:Cancel")
  await app.waitFor('text:state [["/fixture/changed"],""]')
})

test("PATH directory membership and first command are independent in both layouts", async () => {
  const app = await open("./EnvironmentTableProbe.tsx", { platform: "macos", width: 1080, height: 640 })
  await app.waitFor("text:✓ First match")
  expect(app.texts()).toContain("✓")
  expect(app.texts()).toContain("First match")
  await app.setViewport(540, 550)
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
