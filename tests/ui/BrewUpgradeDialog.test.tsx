import { expect, open, test, type App } from "nsh/test"

const screenshots = ""
const keep = "id:brew-upgrade-keep"
const impact = "id:brew-upgrade-impact"
const cleanup = "id:brew-upgrade-cleanup"
const confirm = "id:brew-upgrade-confirm"
const series = "id:brew-upgrade-series"
const close = "id:brew-upgrade-close"
const launch = (dark = false) => open("./BrewUpgradeDialogProbe.tsx", {
  platform: "macos", width: dark ? 900 : 1200, height: 800,
  colorScheme: dark ? "dark" : "light", reducedMotion: true,
})

async function show(app: App, name: string) {
  await app.press("id:" + name)
  await app.waitFor(keep)
  expect(app.accessibility(keep)?.checked).toBe("true")
  expect(app.count(cleanup)).toBe(0)
  expect(app.texts().some(value => value.includes("private-"))).toBe(false)
}

async function shot(app: App, name: string) {
  if (!screenshots) return
  await app.hover("id:brew-upgrade-title")
  await app.wait(180)
  await app.screenshot(screenshots + "/" + name + ".png")
  for (const id of ["title", "warning", "keep", "cleanup", "versions", "series", "impact", "racks", "confirm", "cancel"]) {
    const frame = app.layout("id:brew-upgrade-" + id)
    if (frame) console.log(name, id, JSON.stringify(frame))
  }
}

// Original Electron CSS bounds in docs/v1/evidence/macos/original/homebrew-upgrade.
function near(app: App, selector: string, x: number, y: number, width: number, height: number) {
  const frame = app.layout(selector)!
  for (const delta of [frame.x - x, frame.y - y, frame.width - width, frame.height - height])
    expect(Math.abs(delta)).toBeLessThanOrEqual(3)
  expect(frame.clipped).toBe(false)
}

test("Composer cancels without approval and resets keep-old on the next preview", async () => {
  const app = await launch()
  await show(app, "composer")
  await app.waitFor("text:homebrew/core/composer")
  await app.waitFor("text:2.8.7 → 2.9.0")
  await app.waitFor("text:No related managed services are running.")
  expect(app.count(impact)).toBe(0)
  expect(app.count(series)).toBe(0)
  await shot(app, "composer-confirm")
  near(app, close, 852, 120, 48, 48)
  near(app, "id:brew-upgrade-warning", 316, 176.5, 568, 63)
  near(app, keep, 316, 255.5, 238.6, 32)
  near(app, confirm, 749, 419.5, 135, 32)
  await app.press(keep)
  await app.waitFor(cleanup)
  expect(app.accessibility(keep)?.checked).toBe("false")
  await shot(app, "composer-automatic")
  await app.press("id:brew-upgrade-cancel")
  await app.waitFor("text:decisions cancel")
  await show(app, "composer")
  await app.press(confirm)
  await app.waitFor("text:decisions cancel,keep")
})

test("PHP offers only affected neighbours and the exact service, not the entire Cellar", async () => {
  const app = await launch()
  await show(app, "php")
  await app.waitFor("text:homebrew/core/php")
  await app.waitFor("text:8.4.1, 8.4.2 → 8.5.12")
  await app.waitFor("text:php 8.4.2 — /opt/homebrew/Cellar/php/8.4.2/sbin/php-fpm")
  await app.waitFor(series)
  expect(app.accessibility(impact)?.expanded).toBe(false)
  await shot(app, "php-confirm")
  near(app, confirm, 749, 506.5, 135, 32)
  await app.press(keep)
  await app.press(impact)
  await app.waitFor("text:mariadb, icu4c@78")
  expect(app.accessibility(impact)?.expanded).toBe(true)
  await shot(app, "php-expanded")
  near(app, series, 316, 424.5, 568, 42)
  near(app, confirm, 749, 614.5, 135, 32)
  await app.press(impact)
  expect(app.count("id:brew-upgrade-racks")).toBe(0)
  await app.press(confirm)
  await app.waitFor("text:decisions automatic")
  await show(app, "patch")
  expect(app.count(series)).toBe(0)
  expect(app.accessibility(impact)?.expanded).toBe(false)
  await app.keyboard.press("escape")
  await app.waitFor("text:decisions automatic,cancel")
})

test("Chinese dark preview shows cleanup scope and declines through close or backdrop", async () => {
  const app = await launch(true)
  await show(app, "zh")
  await app.press("label:此次升级保留旧版本")
  await app.waitFor(cleanup)
  await app.press(impact)
  await app.waitFor("text:本次更新将跨 PHP 版本系列，请自行确认配置文件和扩展的兼容性。")
  await app.waitFor("text:将停止的服务")
  await app.waitFor("text:mariadb, icu4c@78")
  await shot(app, "php-expanded-zh-dark")
  near(app, close, 702, 120, 48, 48)
  near(app, cleanup, 166, 274.5, 568, 63)
  near(app, confirm, 645, 572.5, 89, 32)
  await app.press(close)
  await app.waitFor("text:decisions cancel")
  await show(app, "zh")
  await app.press("id:brew-upgrade-backdrop", { position: { x: 8, y: 8 } })
  await app.waitFor("text:decisions cancel,cancel")
})

test("long dependency and service lists scroll without hiding the decision", async () => {
  const app = await launch()
  await show(app, "many")
  await app.press(impact)
  await app.waitFor("id:brew-upgrade-racks")
  expect(app.layout("id:brew-upgrade-racks")!.height).toBeLessThanOrEqual(112)
  await app.scroll("id:brew-upgrade-racks", 3000)
  await app.scroll("id:brew-upgrade-content", 3000)
  expect(app.layout("text:php 8.4.2 — /opt/homebrew/Cellar/php/8.4.2/sbin/php-fpm-39")?.clipped).toBe(false)
  expect(app.layout(confirm)?.clipped).toBe(false)
  await app.press("id:brew-upgrade-cancel")
  await app.waitFor("text:decisions cancel")
})

test("keyboard can review automatic cleanup and affected formulae, then cancel", async () => {
  const app = await launch()
  await show(app, "php")
  await app.keyboard.press("tab")
  await app.keyboard.press("space")
  await app.waitFor(cleanup)
  await app.keyboard.press("tab")
  await app.keyboard.press("space")
  await app.waitFor("text:mariadb, icu4c@78")
  await app.keyboard.press("tab")
  await app.keyboard.press("space")
  await app.waitFor("text:decisions cancel")
})

test("MariaDB names the MySQL link and requires explicit confirmation", async () => {
  const app = await launch(true)
  await show(app, "mariadb")
  await app.waitFor("text:homebrew/core/mysql 9.6.0")
  await app.waitFor("text:解除链接并更新")
  expect(app.layout(confirm)?.clipped).toBe(false)
  await shot(app, "mariadb-conflict")
  await app.press(close)
  await app.waitFor("text:decisions cancel")
  await show(app, "mariadb")
  await app.press(confirm)
  await app.waitFor("text:decisions cancel,keep")
})
