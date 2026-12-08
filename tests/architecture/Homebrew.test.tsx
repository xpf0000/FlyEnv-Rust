import { open, test } from "nsh/test"

test("package confirmation, hidden completion, partial refresh, retry, and teardown", async () => {
  const app = await open("./HomebrewProbe.tsx")
  await app.press("Verify package lifecycle")
  await app.waitFor("Package lifecycle verified")
})
