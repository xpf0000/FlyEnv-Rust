import { expect, open, test, type App } from "nsh/test"

async function command(app: App, line: string) {
  for (const ch of line) await app.keyboard.press(ch === " " ? "space" : ch)
  await app.keyboard.press("enter")
}

test("native Terminal forwards focused keys and Ctrl+C, resumes its live shell and reports exit", async () => {
  const app = await open("./TerminalHarness.tsx", { width: 820, height: 480 })
  await app.press("Test shell")
  await app.waitUntil(() => app.texts().some(value => value.includes("$")), { timeout: 10000 })
  await command(app, "cd /")
  await command(app, "echo 4136")
  await app.waitFor("text:4136")
  await app.press("id:terminal-hide")
  await app.press("Test shell")
  await app.waitFor("text:4136")
  await command(app, "pwd")
  await app.waitFor("text:/")
  await command(app, "sleep 15")
  await app.wait(150)
  await app.keyboard.press("ctrl+c")
  await app.wait(150)
  await command(app, "exit 17")
  await app.waitFor("Exited (17)", {timeout: 5000})
  expect(app.texts()).toContain("Exited (17)")
  await app.press("id:terminal-end")
}, 60000)
