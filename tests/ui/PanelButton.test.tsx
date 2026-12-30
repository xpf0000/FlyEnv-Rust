import { expect, open, test } from "nsh/test"

test("panel actions keep the same slot through startup, failure and retry", async () => {
  const app = await open("./PanelButtonProbe.tsx", { platform: "macos", width: 800, height: 560 })
  await app.waitFor("id:panel")
  const origin = app.layout("id:panel")!
  const after = app.layout("id:after")!.x
  async function check(phase: string, enabled: boolean) {
    await app.waitUntil(() => app.accessibility("id:panel")?.label === phase)
    const frame = app.layout("id:panel")!
    expect(frame.x).toBe(origin.x)
    expect(frame.y).toBe(origin.y)
    expect(frame.width).toBe(32)
    expect(frame.height).toBe(32)
    expect(app.layout("id:after")!.x).toBe(after)
    expect(app.enabled("id:panel")).toBe(enabled)
    expect(!!app.accessibility("id:panel")?.busy).toBe(phase === "opening")
  }
  await check("ready", true)
  await app.press("id:panel")
  await check("opening", false)
  await app.press("id:fail")
  await check("failed", true)
  await app.press("id:panel")
  await app.waitFor("text:2")
  await check("opening", false)
  await app.press("id:lock")
  await check("locked", false)
})
