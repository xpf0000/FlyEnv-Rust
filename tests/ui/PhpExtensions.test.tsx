import { expect, open, test } from "nsh/test"

const screenshots = ""
const first = "id:php-extension-core"
const search = "id:php-extensions-search"
const folder = "id:php-extensions-folder"
const error = "id:php-extensions-error"

for (const mode of ["en", "zh"]) {
  test("PHP loaded extensions survive a failed refresh and reopening in " + mode, async () => {
    const dark = mode === "zh"
    const width = dark ? 900 : 1200
    const app = await open("./PhpExtensionsProbe.tsx", {
      platform: "macos", width, height: 800, reducedMotion: true, colorScheme: dark ? "dark" : "light",
    })
    const press = (name: string) => app.press("id:php-extensions-" + name)
    const shot = async (suffix = "") => {
      if (screenshots) {
        await app.wait(250)
        await app.screenshot(screenshots + "/" + mode + "-php-extension-static" + suffix + ".png")
      }
    }
    await app.press("id:" + mode)
    await app.waitFor(first)
    await app.waitFor(folder)
    expect(app.enabled(folder)).toBe(false)
    expect(app.layout("id:php-extensions")!.width).toBe(width * .8)
    expect(app.layout("id:php-extensions-search-box")!.width).toBe(188)
    const row = app.layout(first)!
    expect(Math.abs(row.y - 178.2)).toBeLessThanOrEqual(1)
    expect(Math.abs(row.height - 53.2)).toBeLessThanOrEqual(1)
    await shot()
    await app.paste(search, { text: "  ZenD " })
    await app.waitFor("id:php-extension-zend%20opcache")
    expect(app.count(first)).toBe(0)
    await shot("-search")
    await app.clear(search)
    await app.type(search, "curl-wide")
    await app.waitFor("id:php-extensions-empty")
    await app.hover(search)
    await app.hover("id:php-extensions-clear")
    await press("clear")
    await app.waitFor(first)
    await press("refresh")
    await app.waitFor("id:php-extensions-loading")
    expect(app.enabled(search)).toBe(false)
    expect(app.enabled("id:php-extensions-refresh")).toBe(false)
    await app.waitFor(error)
    expect(app.enabled(search)).toBe(true)
    expect(app.texts()).toContain("PHP process failed")
    expect(Math.abs(app.layout(first)!.y - row.y - 52)).toBeLessThanOrEqual(1)
    await shot("-error")
    await press("refresh")
    await app.waitUntil(() => app.count(error) === 0)
    await press("ini")
    await app.waitFor("id:php-ini-editor")
    await shot("-ini")
    await app.press("id:php-close-panel")
    await app.waitUntil(() => app.count("id:php-ini-editor") === 0)
    await app.waitFor(first)
    await press("close")
    await app.waitFor("id:" + mode)
    expect(app.texts()).toContain("Reads 3")
    await app.press("id:" + mode)
    await app.waitFor(first)
    await press("close")
    await app.waitFor("id:" + mode)
    expect(app.texts()).toContain("Reads 3")
  })
}

test("PHP loaded extensions open the directory resolved by php-config", async () => {
  const app = await open("./PhpExtensionsProbe.tsx", {
    platform: "macos", width: 1200, height: 800, reducedMotion: true,
  })
  await app.press("id:directory")
  await app.waitFor(folder)
  expect(app.enabled(folder)).toBe(true)
  await app.press(folder)
  await app.press("id:php-extensions-close")
  await app.waitFor("id:directory")
  expect(app.texts()).toContain("Opened /private/tmp/flyenv-php/libs/custom")
})
