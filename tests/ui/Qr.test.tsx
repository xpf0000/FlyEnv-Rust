import { expect, open, test } from "nsh/test"

test("a late QR response cannot replace the newer export", async () => {
  const app = await open("./QrProbe.tsx", { platform: "macos", width: 840, height: 800 })
  await app.waitFor("id:qr-preview")
  await app.clear("id:qr-text")
  await app.type("id:qr-text", "slow")
  await app.waitFor("text:Waiting")
  expect(app.enabled("id:qr-save")).toBe(false)
  await app.clear("id:qr-text")
  await app.type("id:qr-text", "new")
  await app.waitFor("id:qr-preview")
  await app.press("id:finish")
  await app.wait(200)
  await app.press("id:qr-save")
  await app.waitFor("text:new/#000000ff")
})

test("shared picker still commits only on OK without active change", async () => {
  const app = await open("./QrProbe.tsx", { platform: "macos", width: 840, height: 800 })
  await app.press("id:legacy")
  await app.drag("id:picker-area", { x: 55, y: -30 })
  await app.keyboard.press("escape")
  expect(app.texts().includes("#000000")).toBe(true)
  await app.press("id:legacy")
  await app.drag("id:picker-area", { x: 55, y: -30 })
  await app.press("id:picker-ok")
  expect(app.texts().some(t => t.startsWith("rgb"))).toBe(true)
})
