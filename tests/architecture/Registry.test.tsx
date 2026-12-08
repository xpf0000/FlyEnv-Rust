import { expect, open, test } from "nsh/test"

test("registry preserves navigation and module identity", async () => {
  const app = await open("./RegistryProbe.tsx", { platform: "macos", width: 640, height: 480 })
  await app.press("id:exercise-registry")
  expect(app.texts()).toContain("Registry contracts passed")
})
