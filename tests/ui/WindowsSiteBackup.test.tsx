import { expect, open, test } from "nsh/test"

test("an uncertain cancellation cannot leave an apparently valid registration", async () => {
  const app = await open("./WindowsSiteBackupProbe.tsx",{width:960,height:640,platform:"windows"})
  await app.press("id:uncertain")
  await app.waitFor("id:site-import-confirm")
  await app.press("id:site-import-cancel")
  await app.waitFor("id:site-import-error")
  expect(app.count("id:site-import-confirm")).toBe(0)
  expect(app.count("id:site-import-result")).toBe(0)
  await app.press("id:site-import-cancel")
  await app.waitUntil(() => !app.count("id:site-import-dialog"))
  await app.waitFor("text:Calls cancel-uncertain")
})

test("Windows uses its selected backup once and releases cancelled previews", async () => {
  const app = await open("./WindowsSiteBackupProbe.tsx",{width:960,height:640,platform:"windows"})
  for (const id of ["existing","selected"]) {
    await app.press("id:" + id)
    await app.waitFor("text:probe.test")
    expect(app.count("id:site-import-choose")).toBe(0)
    expect(app.count("id:site-import-prepare")).toBe(0)
    expect(app.count("id:site-import-confirm")).toBe(id === "existing" ? 0 : 1)
    await app.press("id:site-import-cancel")
    await app.waitUntil(() => !app.count("id:site-import-dialog"))
  }
  await app.press("id:selected")
  await app.waitFor("id:site-import-confirm")
  await app.press("id:site-import-confirm")
  await app.waitUntil(() => !app.count("id:site-import-dialog"))
  await app.waitFor("text:Calls cancel-existing cancel-selected apply-selected")
})

test("A changed backup keeps the error visible and cannot be submitted again", async () => {
  const app = await open("./WindowsSiteBackupProbe.tsx",{width:960,height:640,platform:"windows"})
  await app.press("id:changed")
  await app.waitFor("id:site-import-confirm")
  await app.press("id:site-import-confirm")
  await app.waitFor("id:site-import-error")
  expect(app.count("id:site-import-confirm")).toBe(0)
  expect(app.count("id:site-import-choose")).toBe(0)
  await app.press("id:site-import-cancel")
  await app.waitUntil(() => !app.count("id:site-import-dialog"))
  await app.waitFor("text:Calls apply-changed")
})
