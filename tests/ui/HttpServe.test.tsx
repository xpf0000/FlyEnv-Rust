import { expect, open, test } from "nsh/test"

test("duplicate IPv4 links render separately while only the active row locks", async () => {
  const app = await open("./HttpServeProbe.tsx", { platform: "macos", width: 960, height: 600 })
  const start = "id:http-serve-start"
  const stop = "id:http-serve-stop"
  await app.waitFor(start)
  expect(app.texts().filter(text => text === "http://192.168.0.1:8080/").length).toBe(2)
  await app.press(start)
  await app.waitFor("text:calls 1")
  expect(app.enabled(start)).toBe(false)
  expect(app.enabled("id:http-serve-card-%2Fa >> id:http-serve-remove")).toBe(false)
  expect(app.enabled(stop)).toBe(true)
  expect(app.enabled("id:tab-http-serve-add")).toBe(true)
  await app.press("id:release")
  expect(app.enabled(start)).toBe(true)
  await app.press(stop)
  await app.waitFor("text:calls 2")
  expect(app.enabled(stop)).toBe(false)
  expect(app.enabled(start)).toBe(true)
})
