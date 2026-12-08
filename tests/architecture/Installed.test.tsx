import { open, test } from "nsh/test"

test("service ownership, concurrent commands and stale status", async () => {
  const app = await open("./InstalledProbe.tsx", { platform: "macos", width: 640, height: 480 })
  await app.press("id:exercise")
  await app.waitFor("text:Installed contracts passed")
})
