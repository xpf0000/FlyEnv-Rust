import { expect, open, test } from "nsh/test"

test("a failed system file read can be retried and a closed read cannot replace a new drawer", async () => {
  const app = await open("./SystemHostsProbe.tsx", { width: 860, height: 640, platform: "macos" })
  await app.waitFor("text:Test file read denied")
  expect(app.shows("id:hosts-content")).toBe(false)
  await app.press("id:hosts-refresh")
  await app.waitFor("text:current file read 2")
  await app.paste("id:hosts-content", {text: "unexpected edit"})
  expect(app.texts().includes("unexpected edit")).toBe(false)
  await app.press("id:hosts-refresh")
  await app.press("id:hosts-close")
  await app.press("id:probe-open")
  await app.waitFor("text:current file read 4")
  await app.waitFor("text:old request completed")
  expect(app.texts().includes("current file read 4")).toBe(true)
  expect(app.texts().includes("old read")).toBe(false)
})
