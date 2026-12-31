import { expect, open, test } from "nsh/test"

test("search and service governance releases keep independent actions, progress and the original busy state", async () => {
  const app = await open("./SearchStaticProbe.tsx", { platform: "macos", width: 1200, height: 800 })
  const ids = ["8.19.27", "1.24.0", "30.2", "0.4.10", "2.1.1", "3.7.5", "0.8.10", "1.33.0", "1.11.0"]
    .map(version => "id:package-" + version)
  for (const id of ids) {
    expect(app.enabled(id)).toBe(true)
    await app.press(id)
    expect(app.enabled(id)).toBe(false)
    expect(app.accessibility(id)?.label?.startsWith("Install ")).toBe(true)
  }
  expect(app.count("text:0%")).toBe(ids.length)
  await app.press("id:unknown-bytes")
  expect(app.count("text:0%")).toBe(ids.length)
  expect(app.count("text:1.0 KiB")).toBe(0)
  await app.press("id:known-total")
  await app.press("id:catalog-refresh")
  expect(app.count("text:25%")).toBe(ids.length)
  expect(app.count("text:Cancel")).toBe(0)
  await app.press("id:rejected")
  expect(app.count("text:25%")).toBe(0)
  for (const id of ids) {
    expect(app.enabled(id)).toBe(true)
    await app.press(id)
  }
  await app.press("id:published")
  for (const id of ids) {
    expect(app.enabled(id)).toBe(true)
    expect(app.accessibility(id)?.label?.startsWith("Uninstall ")).toBe(true)
  }
})

test("the shared static catalog distinguishes a pending query from an empty result", async () => {
  const app = await open("./SearchStaticProbe.tsx", { platform: "macos", width: 1200, height: 800 })
  await app.press("id:loading")
  await app.waitFor("text:Getting available versions...")
  await app.press("id:empty")
  await app.waitFor("text:No available version")
})
