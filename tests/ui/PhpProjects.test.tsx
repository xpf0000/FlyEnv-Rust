import { expect, open, test } from "nsh/test"

test("PHP manual group dispatch preserves managed sibling and startup intent", async () => {
  const app = await open("./PhpProjectsProbe.tsx", { platform: "macos", width: 1200, height: 800 })
  await app.press("id:verify-groups")
  await app.waitFor("text:PHP group dispatch verified")
})

test("PHP manual group uses the earlier ordinary project for a shared port", async () => {
  const app = await open("./PhpProjectsProbe.tsx", { platform: "macos", width: 1200, height: 800 })
  await app.press("id:verify-reverse-order")
  await app.waitFor("text:PHP reverse order verified")
})

const screenshots = ""
for (const mode of ["en", "zh"]) {
  test("PHP projects use the CLI in both editors in " + mode, async () => {
    const dark = mode === "zh"
    const app = await open("./PhpProjectsProbe.tsx", {
      platform: "macos", width: dark ? 900 : 1200, height: 800, reducedMotion: true, colorScheme: dark ? "dark" : "light",
    })
    const shot = async (state = "") => {
      if (!screenshots) return
      await app.wait(300)
      await app.screenshot(screenshots + "/" + mode + "-php-projects" + state + ".png")
    }
    const choices = async () => {
      await app.waitFor("text:8.4.23-/private/tmp/flyenv-php/php-8.4.23/bin/php84")
      await app.waitFor("text:8.3.32-/private/tmp/flyenv-php/php-8.3.32/bin/php")
      const first = app.layout("id:project-choice-" + encodeURIComponent("/private/tmp/flyenv-php/php-8.4.23/bin/php84"))!
      const last = app.layout("id:project-choice-" + encodeURIComponent("/private/tmp/flyenv-php/php-8.3.32/bin/php"))!
      expect(Math.abs(last.y - first.y - 34)).toBeLessThanOrEqual(1)
      expect(first.height).toBeLessThanOrEqual(34)
      expect(first.width).toBeGreaterThan(300)
      expect(app.texts().some(s => s.includes("8.2.0") || s.includes("php-fpm"))).toBe(false)
    }
    const add = "id:project-add"
    await app.press("id:" + mode)
    await app.waitFor("id:project-row-php-0")
    expect(app.count("id:project-run-php-1")).toBe(0)
    await shot()
    await app.scroll("id:project-scroll", 940)
    await app.press("id:project-more-php-0")
    await app.waitFor("id:project-open-PhpStorm-php-0")
    expect(app.texts()).toContain(dark ? "进入 终端" : "Open In Terminal")
    expect(app.texts()).toContain(dark ? "进入 Visual Studio Code 编辑器" : "Open In Visual Studio Code")
    await shot("-menu")
    await app.keyboard.press("escape")
    await app.scroll("id:project-scroll", -940)
    await app.type("id:project-search", " ")
    await app.clear("id:project-search")
    for (let i = 0; i < 2; i++) await app.keyboard.press("tab")
    await app.keyboard.press("f2")
    if (!app.count("id:project-quick-port-php-0")) await app.keyboard.press("space")
    await app.waitFor("id:project-quick-port-php-0")
    await app.scroll("id:project-scroll", 940)
    await app.press("id:project-quick-version-php-0")
    await choices()
    await shot("-quick")
    await app.keyboard.press("escape")
    await app.keyboard.press("escape")
    await app.waitUntil(() => app.enabled(add))
    await app.press(add)
    await app.waitFor("id:project-runtime")
    await shot("-add")
    await app.press("id:project-runtime")
    await choices()
    await shot("-cli")
    await app.keyboard.press("escape")
    await app.keyboard.press("escape")
    await app.scroll("id:project-scroll", 940)
    await app.press("id:project-run-php-0")
    await app.waitFor("id:php-terminal-dispatched")
  })
}
