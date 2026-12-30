// Headless only. Use the test engine's isolated clipboard for real Terminal drags.
import { expect, open, test } from "nsh/test"
import transcript from "../parity/original-renderer/helper-terminal.json"

for (const platform of ["macos", "linux"] as const) {
  test(platform + " installer copies wrapped output without removing hard breaks", async () => {
    const app = await open("./HelperCapture.tsx", { width:800, height:640, platform, clipboard:"test-only" })
    expect(app.clipboardItem()?.text).toBe("test-only")
    await app.press("id:" + platform)
    await app.waitFor("id:helper-fix")
    await app.press("id:helper-fix")
    await app.waitFor("id:helper-close", { timeout:9000 })
    const { prompt, result } = transcript[platform]
    const message = result.trim()
    const first = app.texts().find(text => text.length > 10 && message.startsWith(text))
    if (!first || first.length >= message.length) throw Error("Expected a wrapped result")
    // The driver starts in the middle of a row. End past the last glyph.
    // XTerm keeps the explicit space at the end of the Linux prompt.
    const shortcuts = ["ctrl+c", "ctrl+shift+c"]
    if (platform === "macos") shortcuts.push("cmd+c")
    for (const shortcut of shortcuts) {
      await app.drag("text:" + first, { x:240, y:19 })
      await app.keyboard.press(shortcut)
      await app.waitUntil(() => app.clipboard() === message.slice(Math.round(first.length / 2)))
      const label = prompt.trimEnd()
      await app.drag("text:" + label, { x:240, y:38 })
      await app.keyboard.press(shortcut)
      const expected = prompt.slice(Math.round(label.length / 2)) + "\n" + message
      await app.waitUntil(() => app.clipboard() === expected)
    }
    await app.press("id:helper-confirm")
    await app.waitUntil(() => !app.shows("id:helper-pty"))
  })
}
