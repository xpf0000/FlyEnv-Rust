import { expect, open, test } from "nsh/test"

const screenshots = ""
const near = (n: number, target: number) => expect(Math.abs(n - target)).toBeLessThanOrEqual(1)
for (const mode of ["en", "zh"]) {
  test("MacPorts PHP extension PTY reattaches and ends in " + mode, async () => {
    const dark = mode === "zh"
    const app = await open("./PhpPortTerminalProbe.tsx", {
      platform: "macos", width: dark ? 900 : 1200, height: 800, reducedMotion: true, colorScheme: dark ? "dark" : "light",
    })
    const shot = async (status: string) => {
      if (!screenshots) return
      await app.wait(300)
      await app.screenshot(screenshots + "/" + mode + "-php-extension-port-" + status + ".png")
    }
    const term = "id:brew-task-terminal"
    const end = "id:brew-task-end"
    const source = "id:php-extensions-source"
    const refresh = "id:php-extensions-refresh"
    const install = "id:php-packages-install-"
    app.onDialog(() => dark ? "确定" : "Confirm")
    await app.press("id:" + mode)
    await app.waitFor(source)
    await app.press(source)
    await app.waitFor(install + "apcu")
    await app.press(install + "apcu")
    await app.waitFor(term)
    await shot("running")
    const rect = app.layout(term)!
    near(rect.x, dark ? 213 : 273)
    near(rect.y, 145)
    near(rect.width, dark ? 654 : 894)
    near(rect.height, 551)
    near(app.layout(end)!.y, 737)
    near(app.layout(end)!.height, 32)
    expect(app.count("id:brew-task-status")).toBe(0)
    expect(app.enabled(refresh)).toBe(false)
    await app.press("id:php-extensions-loaded")
    await app.waitFor("id:php-extension-core")
    expect(app.count(term)).toBe(0)
    expect(app.enabled(refresh)).toBe(true)
    await app.press(source)
    await app.waitFor(term)
    await app.press("id:php-extensions-folder")
    await app.waitFor(dark ? "text:确定" : "text:OK")
    expect(app.enabled(refresh)).toBe(false)
    await app.hover(term)
    await shot("finished")
    await app.press(end)
    await app.waitFor("id:php-packages-installed-apcu")
    await app.press(install + "yaml")
    await app.waitFor(term)
    await app.press(end)
    await app.waitFor(install + "yaml")
    await app.press("id:php-extensions-close")
    expect(app.texts()).toContain("Calls php84-apcu php84-yaml canceled")
  })
}
