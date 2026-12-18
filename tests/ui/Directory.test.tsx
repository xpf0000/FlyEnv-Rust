import { expect, open, test, type App } from "nsh/test"

const screenshots = ""
const entry = "id:service-directories"
const dialog = "id:scan-directories"
const backdrop = "id:scan-directories-backdrop"
const close = "id:close-scan-directories"
const add = "id:add-scan-directory"
const replace = "id:replace-scan-directory-"
const remove = "id:remove-scan-directory-"
const retry = "id:directory-retry"
const a = "/Volumes/Dev Tools/已安装"
const b = "/Users/fixture/Runtime"
const c = "/Users/fixture/New SDK"

async function launch(mode: string) {
  const dark = mode === "composer"
  const app = await open("./DirectoryProbe.tsx", {
    platform: "macos", width: dark ? 900 : 1200, height: 800,
    colorScheme: dark ? "dark" : "light", reducedMotion: true,
  })
  await app.press("id:" + mode)
  await app.waitFor(entry)
  return app
}

async function check(app: App, key: string, values: unknown[]) {
  await app.waitFor("text:" + key + " " + JSON.stringify(values))
}

for (const mode of ["unmount", "unmount-failure"]) {
  test("host removal waits for the in-flight write and refreshes once • " + mode, async () => {
    const app = await launch(mode)
    await app.press(entry)
    await app.press(add)
    await app.press(add)
    await app.waitFor("id:settle")
    expect(app.count(dialog)).toBe(0)
    const before = app.texts().find(text => text.startsWith("scans "))
    await app.press("id:settle")
    const committed = mode === "unmount" ? [a, b, c] : [a, b]
    await check(app, "saved", committed)
    await check(app, "scans", [committed])
    expect(before).toBe("scans []")
    expect(app.count(dialog)).toBe(0)
  })
}

test("reopening the same module waits for the detached write before allowing a second edit", async () => {
  const app = await launch("reopen")
  await app.press(entry)
  await app.press(add)
  await app.waitUntil(() => app.count(dialog) === 0)
  await app.press(entry)
  expect(app.enabled(add)).toBe(false)
  await app.waitUntil(() => app.texts().includes(b))
  await check(app, "scans", [[a, b]])
  await app.press(add)
  await check(app, "writes", [[a, b], [a, b, c]])
  await app.press(close)
  await check(app, "scans", [[a, b], [a, b, c]])
})

test("a slow rejected first read cannot replace saved folders with an empty snapshot", async () => {
  const app = await launch("read")
  await app.press(entry)
  expect(app.enabled(add)).toBe(false)
  await app.waitFor(retry)
  expect(app.enabled(add)).toBe(false)
  await check(app, "writes", [])
  await app.press(retry)
  await app.waitUntil(() => app.texts().includes(a))
  await app.press(add)
  await check(app, "writes", [[a, b]])
  await app.waitFor("text:reads 2 picks 1")
  await app.press(close)
  await check(app, "scans", [[a, b]])
})

test("cancel, empty and same-path replacement do not trigger a write or rescan", async () => {
  const app = await launch("unchanged")
  await app.press(entry)
  await app.press(add)
  await app.press(add)
  await app.press(replace + 0)
  await app.waitFor("text:reads 1 picks 3")
  await app.keyboard.press("escape")
  expect(app.count(dialog)).toBe(0)
  await check(app, "writes", [])
  await check(app, "scans", [])
  await check(app, "saved", [a])
})

test("backdrop after undo refreshes once even when the final value equals its initial value", async () => {
  const app = await launch("reverted")
  await app.press(entry)
  await app.press(add)
  await app.press(remove + 1)
  await check(app, "writes", [[a, b], [a]])
  await check(app, "scans", [])
  await app.press(backdrop, { position: { x: 8, y: 8 } })
  await check(app, "scans", [[a]])
  expect(app.count(dialog)).toBe(0)
})

test("pending write locks actions and dismissal, retry reuses the same choice", async () => {
  const app = await launch("write")
  await app.press(entry)
  await app.press(add)
  for (const id of [close, add, replace + 0, remove + 0]) expect(app.enabled(id)).toBe(false)
  await app.keyboard.press("escape")
  await app.press(backdrop, { position: { x: 8, y: 8 } })
  expect(app.count(dialog)).toBe(1)
  await app.waitFor(retry)
  await check(app, "saved", [a])
  expect(app.count(remove + 1)).toBe(0)
  await app.press(retry)
  await app.waitUntil(() => app.texts().includes(b))
  await app.waitFor("text:reads 1 picks 1")
  await check(app, "writes", [[a, b], [a, b]])
  await check(app, "scans", [])
  await app.press(close)
  await check(app, "scans", [[a, b]])
})

test("reloading a stale directory dialog keeps folders imported elsewhere", async () => {
  const app = await launch("external-change")
  const imported = "/Volumes/Imported Versions"
  await app.press(entry)
  await app.press(add)
  await app.waitFor(retry)
  await check(app, "saved", [a, imported])
  await check(app, "writes", [])
  await app.press(retry)
  await app.waitUntil(() => app.texts().includes(imported))
  await app.press(add)
  await check(app, "saved", [a, imported, c])
  await app.press(close)
  await check(app, "scans", [[a, imported, c]])
})

test("close after partial success refreshes just the committed paths even if rescan fails", async () => {
  const app = await launch("partial")
  await app.press(entry)
  await app.press(add)
  await app.press(add)
  await app.waitFor(retry)
  await check(app, "writes", [[a, b], [a, b, c]])
  await check(app, "saved", [a, b])
  await check(app, "scans", [])
  await app.press(close)
  await check(app, "scans", [[a, b]])
  await app.press(entry)
  await app.waitUntil(() => app.texts().includes(b))
  expect(app.count(remove + 2)).toBe(0)
  await app.press(close)
  await check(app, "scans", [[a, b]])
})

for (const mode of ["nginx", "composer"]) {
  test("original directory layout, duplicate rows and long path • " + mode, async () => {
    const app = await launch(mode)
    const dark = mode === "composer"
    const title = dark ? "text:自定义版本路径" : "text:Custom Version Folder Path"
    const left = dark ? 200 : 350
    const near = (id: string, x: number, y: number, width: number, height: number) => {
      const frame = app.layout(id)!
      for (const delta of [frame.x - x, frame.y - y, frame.width - width, frame.height - height])
        expect(Math.abs(delta)).toBeLessThanOrEqual(2)
      expect(frame.clipped).toBe(false)
    }
    const shot = async (name: string) => {
      if (!screenshots) return
      if (name !== "hint") await app.hover(title)
      await app.wait(180)
      await app.screenshot(screenshots + "/custom-path-" + mode + "-" + name + ".png")
    }
    if (dark) near(entry, 139, 98, 20, 20)
    else near(entry, 344, 93, 30, 30)
    await app.hover(entry)
    await app.waitUntil(() => app.texts().some(text => text.includes("bin&sbin")))
    await shot("hint")
    await app.press(entry)
    await app.waitFor(title)
    expect(Math.abs(app.layout(title)!.x - left - 16)).toBeLessThanOrEqual(2)
    expect(app.count("id:save-scan-directories")).toBe(0)
    near(close, left + 452, 120, 48, 48)
    near(add, left + 451, 176.5, 28, 28)
    await shot(dark ? "existing" : "empty")
    if (!dark) {
      await app.press(add)
      await app.press(add)
    }
    await app.press(add)
    await app.waitFor(replace + 2)
    near(replace + 0, left + 405, 263.5, 18, 18)
    near(remove + 2, left + 435, 386.5, 19, 19)
    expect(app.texts().filter(text => text === a)).toHaveLength(2)
    await shot("added")
    await app.press(replace + 1)
    await app.waitUntil(() => app.texts().includes(c))
    expect(app.texts().filter(text => text === a)).toHaveLength(2)
    await shot("replaced")
    await app.press(remove + 0)
    expect(app.texts().filter(text => text.startsWith("/"))).toEqual([c, a])
    await shot("deleted")
    if (dark) await app.keyboard.press("escape")
    else await app.press(close)
    await app.press(entry)
    await app.waitUntil(() => app.texts().includes(c))
    if (!dark) await shot("existing")
    await app.press(remove + 1)
    await app.press(remove + 0)
    await shot("cleared")
    await app.press(add)
    await app.waitUntil(() => app.texts().includes("/Volumes/Build Tools/开发环境/" + "SDK and Packages/".repeat(6) + mode))
    await shot("long")
    await app.press(close)
  })
}
