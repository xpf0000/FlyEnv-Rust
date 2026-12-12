import { expect, open, test } from "nsh/test"

test("stopped service rows reveal actions on hover and show progress only for the active target", async () => {
  const app = await open("./InstalledRowsProbe.tsx", { platform: "macos", width: 884, height: 640 })
  const first = "id:service-start-%2Fa"
  const second = "id:service-start-%2Fb"
  await app.waitFor(first)
  expect(app.layout(second)!.y - app.layout(first)!.y).toBe(53)
  expect(app.layout("text:Path")?.x).toBe(app.layout("id:open-installation-%2Fa")?.x)
  expect(app.viewStyle(first)?.opacity).toBe(1)
  expect(app.viewStyle(second)?.opacity).toBe(0)
  await app.hover("id:open-installation-%2Fb")
  expect(app.viewStyle(second)?.opacity).toBe(1)
  await app.press(second)
  await app.waitFor("label:Loading…")
  expect(app.enabled(second)).toBe(false)
  expect(app.enabled(first)).toBe(false)
  await app.press("id:finish")
  await app.waitFor("id:service-stop-%2Fb")
  await app.waitFor("label:Restart")
  await app.hover("text:Fixture")
  expect(app.viewStyle("id:service-stop-%2Fb")?.opacity).toBe(1)
})

test("same-version remarks stay separate and support submit, cancel and clear", async () => {
  const app = await open("./InstalledRowsProbe.tsx", { platform: "macos", width: 884, height: 640 })
  const pencil = "id:note-%2Fb"
  const input = "id:edit-note-%2Fb"
  expect(app.viewStyle(pencil)?.opacity).toBe(0)
  await app.hover("id:note-cell-%2Fb")
  expect(app.viewStyle(pencil)?.opacity).toBe(1)
  await app.press(pencil)
  await app.type(input, "  friend  ")
  await app.submit(input)
  await app.waitFor('text:saved {"/b":"friend"}')
  await app.press(pencil)
  await app.type(input, "draft")
  await app.keyboard.press("escape")
  await app.waitFor(pencil)
  await app.waitFor('text:saved {"/b":"friend"}')
  await app.press(pencil)
  await app.press("id:clear-note-%2Fb")
  await app.submit(input)
  await app.waitFor('text:saved {"/b":""}')
})

test("moving between remarks saves only the blurred draft and keeps the next editor active", async () => {
  const app = await open("./InstalledRowsProbe.tsx", { platform: "macos", width: 884, height: 640 })
  await app.press("id:note-%2Fa")
  await app.compose("id:edit-note-%2Fa", "bei")
  await app.compose("id:edit-note-%2Fa", "")
  await app.type("id:edit-note-%2Fa", "备注")
  await app.press("id:note-%2Fb")
  await app.type("id:edit-note-%2Fb", "draft")
  await app.waitFor('text:saved {"/a":"备注"}')
  expect(app.value("id:edit-note-%2Fb")).toBe("draft")
  expect(app.accessibility("id:open-invalid-%2Fbad")?.description).toBe("Version unavailable")
  expect(app.layout("id:open-invalid-%2Fbad")?.width).toBe(
    app.layout("id:open-installation-%2Fa")?.width,
  )
})
