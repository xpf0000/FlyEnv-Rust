import { expect, open, test } from "nsh/test"

test("independent terminal providers isolate shared numeric handles and hidden exit events", async () => {
  const app = await open("./TerminalProviders.tsx", { width: 820, height: 480 })
  await app.press("Open alpha")
  await app.waitFor("text:alpha-output")
  await app.press("id:terminal-hide")
  await app.press("Open beta")
  await app.waitFor("text:beta-output")
  await app.press("Finish alpha")
  await app.waitUntil(() => app.texts().some((text) => text.includes("alpha-exit-17")))
  expect(app.shows("text:beta-title")).toBe(true)
  await app.press("id:terminal-end")
  await app.press("Resume alpha")
  await app.waitFor("Exited (17)")
  expect(app.texts().find((text) => text.includes("alpha-open"))).toBe(
    "alpha-open / beta-open / alpha-exit-17 / beta-exit-0 / alpha-resume",
  )
  await app.press("id:terminal-end")
})
