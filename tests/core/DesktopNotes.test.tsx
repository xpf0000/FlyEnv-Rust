import { open, test } from "nsh/test"

test("desktop version notes survive edits and never move to a replacement at the same path", async () => {
  const app = await open("./DesktopNotesProbe.tsx", { platform: "macos", width: 980, height: 300 })
  await app.press("id:exercise")
  const checked = "desktop different changed 1 native"
  await app.waitFor("text:" + [checked, checked, "desktop different"].join(" "))
})
