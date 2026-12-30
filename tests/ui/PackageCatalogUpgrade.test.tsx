import { expect, open, test } from "nsh/test"

const screenshots = ""
const update = "id:upgrade-brew-"
const clean = "id:cleanup-brew-"
const change = "id:change-brew-"
const confirm = "id:brew-cleanup-confirm"
const warning = "id:brew-update-warning"
const tap = encodeURIComponent("shivammathur/php/php@8.4")

async function launch(mode: string) {
  const dark = mode === "dark"
  const app = await open("./PackageCatalogUpgradeProbe.tsx", {
    platform: "macos", width: dark ? 900 : 1200, height: 800,
    colorScheme: dark ? "dark" : "light", reducedMotion: true,
  })
  await app.press("id:" + mode)
  const shot = async (state: string) => {
    if (!screenshots) return
    await app.hover(dark ? "text:库" : "text:Library")
    await app.wait(220)
    await app.screenshot(screenshots + "/" + state + ".png")
    const name = state.startsWith("php") ? "php" : "composer"
    for (const id of [update + name, clean + name, change + name, warning, confirm]) {
      const frame = app.layout(id)
      if (frame) console.log(state, id, JSON.stringify(frame))
    }
  }
  return { app, shot }
}

test("brew metadata belongs to the requested module and generation", async () => {
  const { app } = await launch("contracts")
  await app.waitFor("text:passed")
})

test("single installed version updates by stable release and keeps revision in the snapshot", async () => {
  const { app, shot } = await launch("composer")
  await app.waitFor(update + "composer")
  expect(app.texts()).toContain("2.9.0")
  expect(app.texts()).toContain("2.8.7")
  expect(app.texts()).not.toContain("2.9.0_1")
  expect(app.count(clean + "composer")).toBe(0)
  await shot("composer-outdated")
  await app.press("id:copy-catalog-brew-composer-2.9.0")
  expect(app.clipboard()).toBe("brew uninstall composer")
  expect(app.texts()).toContain("idle")
  await app.press(update + "composer")
  await app.waitFor("text:update composer 2.9.0_1")
})

test("multiple kegs allow confirmation only on the requested row, pinned cannot update", async () => {
  const { app, shot } = await launch("php")
  await app.waitFor(clean + "php")
  await app.waitFor("text:8.4.22")
  expect(app.texts().includes("Pinned in Homebrew")).toBe(false)
  expect(app.enabled(update + tap)).toBe(false)
  expect(app.count(clean + tap)).toBe(0)
  expect(app.enabled(change + tap)).toBe(true)
  expect(app.texts()).toContain("8.4.1, 8.4.2")
  const positions = [update, clean, change].map(prefix => app.layout(prefix + "php")!)
  for (let index = 0; index < 3; index++) {
    const frame = positions[index]
    expect(Math.abs(frame.height - 20)).toBeLessThanOrEqual(1)
    expect(frame.clipped).toBe(false)
    if (index) expect(Math.abs(frame.x - positions[index-1].x - positions[index-1].width - 12)).toBeLessThanOrEqual(2)
  }
  await shot("php-outdated")
  await app.press(clean + "php")
  await app.waitFor(confirm)
  const decision = app.layout(confirm)!
  expect(Math.abs(decision.height - 24)).toBeLessThanOrEqual(1)
  expect(Math.abs(decision.y - 395)).toBeLessThanOrEqual(3)
  expect(decision.clipped).toBe(false)
  expect(app.texts().some(text => text.includes("homebrew/core/php"))).toBe(true)
  await shot("php-cleanup")
  await app.press("id:brew-cleanup-cancel")
  expect(app.texts()).toContain("idle")
  await app.press(clean + "php")
  await app.keyboard.press("escape")
  expect(app.count(confirm)).toBe(0)
  await app.press(clean + "php")
  await app.press(confirm)
  await app.waitFor("text:cleanup php receipt-php")
  await app.press("id:toggle-busy")
  for (const prefix of [update, clean, change]) expect(app.enabled(prefix + "php")).toBe(false)
  await app.press("id:tab-port")
  await app.waitFor("id:change-port-php")
  expect(app.enabled("id:change-port-php")).toBe(true)
  expect(app.count(update + "php")).toBe(0)
  expect(app.count(clean + "php")).toBe(0)
})

test("up-to-date multi-version formula can still clean and uninstall", async () => {
  const { app, shot } = await launch("kept")
  await app.waitFor("text:2.8.7, 2.9.0")
  expect(app.texts().includes("Up to date")).toBe(false)
  expect(app.count(update + "composer")).toBe(0)
  expect(app.enabled(clean + "composer")).toBe(true)
  expect(app.enabled(change + "composer")).toBe(true)
  await shot("composer-kept")
})

test("a background refresh closes the previous confirmation for the same formula", async () => {
  const { app } = await launch("refresh")
  await app.waitFor("text:loaded 1")
  await app.press("id:queue-refresh")
  await app.press(clean + "php")
  await app.waitFor(confirm)
  await app.waitFor("text:loaded 2")
  await app.waitUntil(() => app.count(confirm) === 0)
  await app.press(clean + "php")
  await app.press(confirm)
  await app.waitFor("text:cleanup php generation-2")
})

test("disabled formula keeps cleanup available", async () => {
  const { app } = await launch("disabled")
  await app.waitFor("text:8.4.1, 8.4.2")
  expect(app.texts().includes("Formula disabled")).toBe(false)
  expect(app.enabled(update + "php")).toBe(false)
  expect(app.enabled(clean + "php")).toBe(true)
})

test("a provider without update or cleanup operations shows no dead links", async () => {
  const { app } = await launch("ordinary")
  await app.waitFor("text:8.4.22")
  expect(app.texts().includes("Pinned in Homebrew")).toBe(false)
  expect(app.count(update + "php")).toBe(0)
  expect(app.count(clean + "php")).toBe(0)
  expect(app.enabled(change + "php")).toBe(true)
})

test("identity uncertainty excludes cleanup and an unrelated lookup failure retains ordinary actions", async () => {
  const { app, shot } = await launch("partial")
  await app.waitFor(warning)
  expect(Math.abs(app.layout(warning)!.height - 68.5)).toBeLessThanOrEqual(1)
  await app.waitFor("text:8.4.1, 8.4.2")
  expect(app.texts().includes("Cannot verify installation source or architecture")).toBe(false)
  expect(app.enabled(update + "php")).toBe(false)
  expect(app.count(clean + "php")).toBe(0)
  expect(app.count(update + tap)).toBe(0)
  expect(app.texts().some(text => text.includes("metadata query timed out"))).toBe(true)
  await app.waitFor("id:brew-installed-" + tap)
  await shot("php-identity")
  await app.press(change + tap)
  await app.waitFor("text:run shivammathur/php/php@8.4")
})

test("metadata transport failure leaves installs and uninstalls usable", async () => {
  const { app } = await launch("offline")
  await app.waitFor(warning)
  await app.waitFor("text:catalog worker exited")
  expect(app.count(update + "php")).toBe(0)
  expect(app.enabled(change + "php")).toBe(true)
  await app.press(change + "php%408.3")
  await app.waitFor("text:run php@8.3")
})

test("Chinese dark catalog and cleanup at 900 points", async () => {
  const { app, shot } = await launch("dark")
  await app.waitFor("text:8.4.22")
  expect(app.texts().includes("已在 Homebrew 中固定")).toBe(false)
  for (const prefix of [update, clean, change]) expect(app.layout(prefix + "php")?.clipped).toBe(false)
  await shot("php-outdated-zh-dark")
  await app.press(clean + "php")
  await app.waitFor(confirm)
  expect(app.layout(confirm)?.clipped).toBe(false)
  await shot("php-cleanup-zh-dark")
})

test("a revision-only update shows the exact target beside the installed stable version", async () => {
  const { app } = await launch("revision")
  await app.waitFor(update + "composer")
  expect(app.texts()).toContain("2.9.0_1")
  expect(app.texts()).toContain("2.9.0")
})
