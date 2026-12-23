import { expect, open, test } from "nsh/test"

test("static table uses the selected release URL, disk status and transfer phase", async () => {
  const app = await open("./StaticVersionsProbe.tsx", {
    platform: "macos",
    width: 800,
    height: 600,
  })
  await app.waitFor("text:Library")
  await app.waitFor("label:Installed External")
  expect(app.shows("text:Unmanaged")).toBe(false)
  expect(app.accessibility("label:Uninstall External")?.disabled).toBe(true)
  await app.press("label:Copy Fixture-8.0.1.2.3")
  await app.waitUntil(() => app.clipboard() === "https://example.invalid/new")
  await app.press("id:package-8.0.1.2.3")
  await app.waitFor("text:Verifying 100%")
  expect(app.accessibility("label:Uninstall Fixture-7.0")?.disabled).toBe(true)
  expect(app.shows("label:Installed Fixture-8.0.1.2.3")).toBe(false)
  await app.press("id:unknown")
  await app.waitFor("text:Downloading 0 B")
  expect(app.shows("text:Verifying 100%")).toBe(false)
  await app.press("id:received")
  await app.waitFor("text:Downloading 1.0 KiB")
  await app.press("id:known")
  await app.waitFor("text:Downloading 25%")
  await app.press("label:Cancel Fixture-8.0.1.2.3")
  await app.waitFor("text:Cancelled")
  await app.press("label:Retry Fixture-8.0.1.2.3")
  await app.waitFor("text:Verifying 100%")
  await app.press("id:publish")
  await app.waitFor("label:Installed Fixture-8.0.1.2.3")
  await app.press("label:Uninstall Fixture-8.0.1.2.3")
  await app.waitFor("label:Installed Fixture-8.0.1.2.3")
  app.onDialog(() => "Confirm")
  await app.press("label:Uninstall Fixture-8.0.1.2.3")
  await app.waitFor("text:removed https://example.invalid/new")
  await app.press("label:Install Mirror-B")
  await app.waitFor("text:started https://example.invalid/mirror-b")
  expect(app.shows("label:Cancel Mirror-A")).toBe(false)
  await app.waitFor("label:Cancel Mirror-B")
})

test("catalog failure stays distinct from an empty successful refresh", async () => {
  const app = await open("./StaticVersionsProbe.tsx", {
    platform: "macos",
    width: 830,
    height: 600,
  })
  await app.press("id:catalog-error")
  await app.waitFor("text:Catalog offline")
  await app.press("text:Retry")
  await app.waitFor("text:No data")
  expect(app.shows("text:Catalog offline")).toBe(false)
})
