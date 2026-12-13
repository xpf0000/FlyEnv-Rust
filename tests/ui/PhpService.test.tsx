import { expect, open, test } from "nsh/test"

const screenshots = ""
const bin = (version: string) => "/private/tmp/flyenv-php/php-" + version + "/sbin/php-fpm"
const first = bin("8.4.23"), second = bin("8.3.32")
const row = (key: string, path = first) => "id:" + key + "-" + encodeURIComponent(path)

async function launch(mode: string) {
  const dark = mode.endsWith("dark")
  const app = await open("./PhpServiceProbe.tsx", {
    platform: "macos", width: dark ? 900 : 1200, height: 800, reducedMotion: true,
    colorScheme: dark ? "dark" : "light",
  })
  await app.press("id:" + mode)
  await app.waitFor(row("details"))
  const shot = async (stage: string) => {
    if (screenshots) await app.screenshot(screenshots + "/" + mode + "-" + stage + ".png")
  }
  return { app, shot }
}

test("CLI menu binds configuration and Open to the clicked row and keeps aliases", async () => {
  const { app, shot } = await launch("cli")
  expect(app.texts()).toContain("CLI")
  expect(app.count(row("service-start"))).toBe(0)
  await shot("service")
  await app.hover(row("details"))
  await app.waitFor(row("command-open"))
  await shot("menu")
  const y = ["command-open", "ini", "disable", "error", "extensions", "command-path", "command-alias"]
    .map(key => app.layout(row(key))!.y)
  for (let index = 1; index < y.length; index++) {
    expect(Math.abs(y[index] - y[index - 1] - 35.6)).toBeLessThanOrEqual(1)
  }
  expect(app.count(row("conf"))).toBe(0)
  await app.press(row("ini"))
  await app.waitFor("text:ini " + first)
  expect(app.count(row("command-alias"))).toBe(0)
  await app.press(row("details", second))
  await app.press(row("command-open", second))
  await app.waitFor("text:open " + second)
  await app.press(row("details"))
  await app.press(row("command-alias"))
  await app.waitFor("id:alias-add")
  await app.press("id:alias-close")
})

test("a selected but stopped FPM row still waits for hover and its busy state is local", async () => {
  const { app, shot } = await launch("fpm")
  const start = row("service-start")
  const restart = row("service-restart", second)
  expect(app.count(row("note-cell"))).toBe(0)
  expect(app.texts()).not.toContain("PID 42")
  expect(app.viewStyle(start)?.opacity).toBe(0)
  await shot("service")
  await app.hover(row("open-installation"))
  expect(app.viewStyle(start)?.opacity).toBe(1)
  expect(app.layout(start)?.width).toBe(28)
  expect(app.layout(restart)!.x - app.layout(row("service-stop", second))!.x).toBe(40)
  await app.press(start)
  await app.waitFor("text:start " + first)
  expect(app.enabled(start)).toBe(false)
  expect(app.enabled(restart)).toBe(true)
  await shot("busy")
  await app.press(restart)
  await app.waitFor("text:restart " + second)
  await app.press("id:ready")
  await app.waitFor(row("service-stop"))
  await shot("running")
  await app.press(row("service-stop"))
  await app.waitFor("text:stop " + first)
  expect(app.enabled(row("service-stop", second))).toBe(true)
  await app.press("id:invalid")
  const bad = "/private/tmp/invalid/sbin/php-fpm"
  const malformed = row("open-invalid", bad)
  expect(app.accessibility(malformed)?.description).toBe("php-fpm: missing library")
  expect(app.count(row("service-start", bad))).toBe(0)
  await app.hover(malformed)
  await app.wait(700)
  await shot("invalid")
  await app.press(malformed)
  await app.waitFor("text:open " + bad)
})

test("both tables keep their columns and ordered actions in a 900 point dark window", async () => {
  for (const mode of ["cli-dark", "fpm-dark"]) {
    const { app, shot } = await launch(mode)
    const fpm = mode === "fpm-dark"
    expect(app.texts()).toContain("环境变量")
    expect(app.texts()).toContain("别名")
    expect(app.texts()).toContain("php84")
    expect(app.count(row("note-cell"))).toBe(fpm ? 0 : 1)
    await shot("service")
    await app.press(row("details"))
    await app.waitFor(row("command-alias"))
    await shot("menu")
    expect(app.count(row("conf"))).toBe(fpm ? 1 : 0)
    if (fpm) {
      for (const key of ["error", "conf", "fpm-log", "slow", "extensions"]) {
        expect(app.layout(row(key))!.clipped).toBe(false)
      }
      await app.press(row("slow"))
      await app.waitFor("text:slow " + first)
    } else {
      await app.keyboard.press("escape")
      await app.waitUntil(() => app.count(row("command-open")) === 0)
    }
  }
})
