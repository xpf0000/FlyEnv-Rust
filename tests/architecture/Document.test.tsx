import { open, test } from "nsh/test"

test("document revisions and independent drafts", async () => {
  const app = await open("./DocumentProbe.tsx", { platform: "macos", width: 640, height: 480 })
  await app.press("id:exercise")
  await app.waitFor("text:Document contracts passed")
})
