import { expect, open, test } from "nsh/test"

test("notifications preserve history, domain error details and reactive translation", async () => {
  const app = await open("./NotificationProbe.tsx", { platform: "macos", width: 700, height: 400 })
  await app.press("id:history")
  await app.waitFor("text:60 | info | 60 | 1")
  await app.press("id:error")
  await app.waitFor("text:The configured port is in use. · bind() failed | error | 60 | 2")
  await app.press("id:raw")
  await app.waitFor("text:Operation failed · unstructured | error | 60 | 3")
  await app.press("id:params")
  await app.waitFor("text:Homebrew command exited with code 17. | info | 60 | 4")
  await app.press("id:translate")
  await app.waitFor("text:Homebrew 命令已退出，退出码 17。 | info | 60 | 4")
  await app.press("id:dismiss")
  await app.waitFor("text:dismissed | info | 60 | 4")
})

test("notices share the top layer with tasks and dismiss only their own event", async () => {
  const app = await open("./NotificationProbe.tsx", { platform: "macos", width: 700, height: 500 })
  const centered = (kind: string, tone: string) => {
    const toast = app.layout("id:" + kind + "-" + tone)!
    for (const part of ["icon", "close"]) {
      const box = app.layout("id:" + kind + "-" + part)!
      expect(box.width === 16 && box.height === 16).toBe(true)
      expect(Math.abs(box.y + box.height / 2 - toast.y - toast.height / 2) < 1).toBe(true)
    }
  }
  await app.press("id:pending")
  await app.waitFor("id:notice-info")
  centered("notice", "info")
  await app.press("id:saved")
  await app.press("id:finish")
  await app.waitFor("id:notice-success")
  centered("notice", "success")
  expect(app.count("id:notice-close")).toBe(1)
  expect(app.accessibility("id:notice-success")?.label).toBe("Saved · example.conf")
  const saved = app.layout("id:notice-success")!
  expect(Math.abs(saved.y - 16) < 1 && Math.abs(saved.x + saved.width / 2 - 350) < 1).toBe(true)
  await app.press("id:error")
  await app.waitFor("id:notice-error")
  centered("notice", "error")
  expect(app.accessibility("id:notice-error")?.label).toContain("bind() failed")
  expect(app.count("id:notice-success")).toBe(0)
  await app.press("id:task")
  await app.waitFor("id:message-info")
  centered("message", "info")
  const task = app.layout("id:message-info")!
  expect(app.layout("id:notice-error")!.y >= task.y + task.height + 15).toBe(true)
  await app.press("id:message-close")
  await app.waitUntil(() => !app.count("id:message-info"))
  expect(app.count("id:notice-error")).toBe(1)
  await app.press("id:notice-close")
  await app.waitUntil(() => !app.count("id:notice-close"))
  await app.waitFor("text:dismissed | info | 4 | ")
})
