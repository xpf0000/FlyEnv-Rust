import { expect, open, test } from "nsh/test"

test("an export error or unfinished encoding cannot open the native save panel", async () => {
  const app = await open("./HttpServeOrderProbe.tsx", { platform: "macos", width: 960, height: 720 })
  const link = "label:http://localhost:8080/"
  const save = "id:url-qr-save"
  await app.waitFor(link)
  await app.hover(link)
  await app.waitFor("id:url-qr-image")
  await app.hover(save)
  await app.press(save)
  await app.waitFor("id:message-error")
  expect(app.shows("text:exports 1 panels 0")).toBe(true)
  expect(app.count("id:notice-close")).toBe(0)
  await app.press("id:message-close")
  await app.hover(link)
  await app.waitFor(save)
  await app.hover(save)
  await app.press(save)
  await app.waitFor("text:exports 2 panels 0")
  expect(app.enabled(save)).toBe(false)
  await app.press("id:release")
  await app.waitFor("text:exports 2 panels 1")
})
