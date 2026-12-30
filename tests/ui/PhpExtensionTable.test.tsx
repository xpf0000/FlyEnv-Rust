import { expect, open, test } from "nsh/test"

const screenshots = ""
const id = (suffix: string) => "id:php-packages-" + suffix
const search = id("search")
const names = ["redis", "xdebug", "apcu", "imagick", "yaml"]
const closeTo = (value: number, target: number) => expect(Math.abs(value - target)).toBeLessThanOrEqual(1)

for (const mode of ["en", "zh"]) {
  for (const source of ["brew", "port"]) {
    test("PHP " + source + " package rows, search and actions in " + mode, async () => {
      const dark = mode === "zh"
      const brew = source === "brew"
      const app = await open("./PhpExtensionTableProbe.tsx", {
        platform: "macos", width: dark ? 900 : 1200, height: 800, reducedMotion: true,
        colorScheme: dark ? "dark" : "light",
      })
      const shot = async (suffix = "") => {
        if (screenshots) {
          await app.wait(250)
          await app.screenshot(screenshots + "/" + mode + "-php-extension-" + source + suffix + ".png")
        }
      }
      await app.press("id:" + mode + "-" + source)
      await app.waitFor(id("row-yaml"))
      await shot()
      closeTo(app.layout(id("table"))!.y, 125)
      closeTo(app.layout(id("action"))!.width, brew ? 190 : 150)
      closeTo(app.layout(id("search-box"))!.width, dark && brew ? 179.44 : 188)
      let top = 178.2
      for (const name of names) {
        const row = app.layout(id("row-" + name))!
        const height = brew && name === "redis" ? (dark ? 81.39 : 113.59) : 53.2
        closeTo(row.y, top)
        closeTo(row.height, height)
        top += height
        const installed = name === "redis" || name === "xdebug"
        for (const kind of ["installed", "toggle", "copy", "delete"]) expect(app.count(id(kind + "-" + name))).toBe(installed ? 1 : 0)
        expect(app.count(id("install-" + name))).toBe(installed ? 0 : 1)
        expect(app.count(id("template-" + name))).toBe(name === "xdebug" ? 1 : 0)
      }
      expect(app.layout(id("toggle-redis"))!.x - app.layout(id("installed-redis"))!.x).toBeGreaterThan(80)
      const calls: string[] = []
      const click = async (kind: string, name: string) => {
        await app.press(id(kind + "-" + name))
        calls.push(kind + ":" + (brew ? "shivammathur/extensions/" + name + "@8.4" : "php84-" + name))
      }
      expect(app.count(id("upgrade-redis"))).toBe(brew ? 1 : 0)
      expect(app.count(id("cleanup-redis"))).toBe(brew ? 1 : 0)
      if (brew) {
        await click("upgrade", "redis")
        await app.press(id("cleanup-redis"))
        await app.press("id:brew-cleanup-cancel")
        await click("cleanup", "redis")
        await app.press("id:brew-cleanup-confirm")
        await app.press("id:probe-eligible")
        expect(app.enabled(id("upgrade-redis"))).toBe(false)
        expect(app.enabled(id("cleanup-redis"))).toBe(true)
        await app.press("id:probe-eligible")
      }
      await click("install", "imagick")
      await app.press("id:probe-busy")
      await app.waitFor(id("loading"))
      expect(app.enabled(search)).toBe(false)
      expect(app.enabled(id("copy-redis"))).toBe(false)
      await app.press("id:probe-busy")
      await app.waitUntil(() => app.enabled(search))
      await app.press("id:probe-blocked")
      expect(app.enabled(id("install-apcu"))).toBe(false)
      if (brew) {
        expect(app.enabled(id("upgrade-redis"))).toBe(false)
        expect(app.enabled(id("cleanup-redis"))).toBe(false)
      }
      await app.paste(search, { text: "  XDEBUG-wide " })
      await app.waitUntil(() => app.count(id("row-redis")) === 0)
      await app.waitFor(id("row-xdebug"))
      await shot("-search")
      await click("copy", "xdebug")
      await click("template", "xdebug")
      await click("delete", "xdebug")
      await app.clear(search)
      await app.type(search, "AgI")
      await app.waitFor(id("row-imagick"))
      expect(app.count(id("row-apcu"))).toBe(0)
      await app.clear(search)
      await app.type(search, "missing")
      await app.waitFor(id("empty"))
      await app.hover(search)
      await app.hover(id("clear"))
      await app.press(id("clear"))
      await app.waitFor(id("row-yaml"))
      await app.press("id:probe-close")
      await app.waitFor("id:en-brew")
      expect(app.texts()).toContain("Calls " + calls.join("|"))
    })
  }
}
