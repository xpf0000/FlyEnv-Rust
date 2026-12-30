import { expect, open, test } from "nsh/test"

test("insetting Static library names does not change inline Homebrew rows", async () => {
  const app = await open("./SearchBrewProbe.tsx", { platform: "macos", width: 980, height: 650 })
  const pitch = async (name: string) => {
    const prefix = "id:copy-catalog-brew-" + name
    await app.waitFor(prefix + "%408-8.1")
    return app.layout(prefix + "%408-8.1")!.y - app.layout(prefix + "-8.1")!.y
  }
  expect(await pitch("gradle")).toBe(55)
  const refreshY = app.layout("id:catalog-refresh")!.y
  await app.press("id:switch-source")
  await app.waitFor("text:Getting available versions...")
  await app.press("id:finish")
  const service = await pitch("typesense-server")
  expect(app.layout("id:catalog-refresh")!.y - refreshY).toBe(0.5)
  expect(service).toBeGreaterThanOrEqual(49)
  expect(service).toBeLessThan(50)
})
