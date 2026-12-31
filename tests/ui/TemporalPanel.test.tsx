import { expect, open, test } from "nsh/test"

test("only the latest release query uses the Temporal UI download message", async () => {
  const app = await open("./TemporalPanelProbe.tsx", {platform:"linux", width:1200, height:800})
  await app.press("id:init")
  await app.waitFor("id:temporal-web")
  const expected = ["Download file failed!", "HTTP 403 for ui-server.tar.gz",
    "No matching Temporal UI release asset", "UI owner changed"]
  for (const [index, text] of expected.entries()) {
    await app.press("id:temporal-web")
    await app.waitFor("id:message-error")
    const messages = app.texts().join(" ")
    expect(messages.includes(text)).toBe(true)
    expect(messages.includes("releases/latest")).toBe(false)
    expect(messages.includes("Download file failed!")).toBe(index === 0)
    expect(messages.includes("Requests " + (index + 1) + " unexpected none")).toBe(true)
    expect(app.enabled("id:temporal-web")).toBe(true)
    await app.press("id:message-close")
    await app.waitUntil(() => !app.count("id:message-error"))
  }
})
