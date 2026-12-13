import { expect, open, test } from "nsh/test"

const screenshots = ""
const id = (suffix: string) => "id:php-disabled-" + suffix

async function launch(mode: string) {
  const dark = mode === "zh"
  const app = await open("./PhpDisabledProbe.tsx", {
    platform: "macos", width: dark ? 900 : 1200, height: 800, reducedMotion: true,
    colorScheme: dark ? "dark" : "light",
  })
  const press = (suffix: string) => app.press(id(suffix))
  const checked = (name: string) => app.accessibility(id("check-" + name))?.checked
  const field = async (value: string) => {
    await app.waitFor(id("input"))
    await app.clear(id("input"))
    await app.type(id("input"), value)
    await press("confirm")
  }
  const shot = async (suffix = "") => {
    if (screenshots) {
      await app.wait(250)
      await app.screenshot(screenshots + "/" + mode + "-php-disable" + suffix + ".png")
    }
  }
  await app.press("id:" + mode)
  await app.waitFor(id(mode === "fail" ? "retry" : "check-exec"))
  return { app, press, checked, field, shot }
}

for (const mode of ["en", "zh"]) {
  test("Disable Functions keeps php.ini selection separate from candidate edits in " + mode, async () => {
    const zh = mode === "zh"
    const { app, press, checked, field, shot } = await launch(mode)
    expect(app.layout("id:php-disabled")!.width).toBe(zh ? 675 : 900)
    expect(checked("exec")).toBe("true")
    expect(checked("hidden_fixture")).toBe("true")
    expect(checked("system")).toBe("false")
    await shot()
    await press("edit-hidden_fixture")
    await press("delete-hidden_fixture")
    expect(app.count(id("dialog"))).toBe(0)
    await app.type(id("search"), "  SySTem-wide ")
    await app.waitUntil(() => app.count(id("check-exec")) === 0)
    await app.waitFor(id("check-system"))
    await shot("-search")
    await press("check-system")
    await app.hover(id("search"))
    await app.hover(id("clear"))
    await press("clear")
    await app.waitFor(id("check-exec"))
    expect(checked("system")).toBe("true")
    await press("add")
    await field("   ")
    await app.waitFor("text:" + (zh ? "请输入函数名称" : "Please enter function name"))
    await field("exec")
    await app.waitFor("text:" + (zh ? "函数已存在" : "Function already exists"))
    await field("9foo")
    await app.waitFor("text:" + (zh ? "无效的函数名称.函数名称只能包含字母、数字、下划线" :
      "Invalid function name. Function name can only contain letters, numbers, and underscores"))
    await shot("-invalid")
    await field("new_fixture")
    await app.waitFor(id("edit-new_fixture"))
    const rows = ["exec", "hidden_fixture", "system", "new_fixture"].map(name => app.layout(id("check-" + name))!.y)
    for (let i = 1; i < rows.length; i++) expect(Math.abs(rows[i] - rows[i - 1] - 51.2)).toBeLessThanOrEqual(1)
    await press("edit-new_fixture")
    await app.waitFor(id("input"))
    expect(app.value(id("input"))).toBe("new_fixture")
    await shot("-edit")
    await field("New_Fixture")
    await app.waitFor(id("delete-New_Fixture"))
    await press("delete-New_Fixture")
    await app.waitFor("text:" + (zh ? "确认删除?" : "Confirm the deletion?"))
    await shot("-delete")
    await press("confirm")
    await app.waitUntil(() => app.count(id("delete-New_Fixture")) === 0)
    await press("ini")
    await press("save")
    await press("close")
    await app.waitFor("text:Events 5")
    for (const message of ["First new_fixture", "First New_Fixture", "First exec",
      "Opened exec,hidden_fixture", "Saved exec,hidden_fixture,system"]) {
      expect(app.texts()).toContain(message)
    }
    await app.press("id:" + mode)
    await app.waitFor(id("check-system"))
    expect(checked("system")).toBe("true")
  })
}

test("editing a selected candidate preserves its old php.ini name until unchecked", async () => {
  const { app, press, field, checked } = await launch("en")
  await press("delete-exec")
  await press("cancel")
  await press("edit-exec")
  await field("exec")
  await app.waitUntil(() => app.count(id("dialog")) === 0)
  await press("edit-exec")
  await field("renamed")
  await app.waitFor(id("check-renamed"))
  expect(checked("renamed")).toBe("false")
  expect(checked("exec")).toBe("true")
  await press("check-exec")
  await app.waitUntil(() => app.count(id("check-exec")) === 0)
  await press("close")
  await app.waitFor("text:Events 1")
  await app.press("id:en")
  await app.waitFor(id("check-exec"))
  expect(checked("exec")).toBe("true")
  expect(checked("renamed")).toBe("false")
})

test("failed reads can retry and failed writes preserve the last saved lists", async () => {
  const { app, checked, field, press } = await launch("fail")
  expect(app.enabled(id("save"))).toBe(false)
  await press("retry")
  await app.waitFor(id("check-system"))
  await press("add")
  await field("unsaved")
  await app.waitUntil(() => app.count(id("dialog")) === 0)
  expect(app.count(id("check-unsaved"))).toBe(0)
  await press("check-system")
  await press("save")
  expect(checked("system")).toBe("true")
  await press("close")
  await app.waitFor("text:Events 0")
  await app.press("id:en")
  await app.waitFor(id("check-system"))
  expect(checked("system")).toBe("false")
  expect(app.count(id("check-unsaved"))).toBe(0)
})
