import { expect, open, test } from "nsh/test"

test("MariaDB service, tray, startup and catalog registration", async () => {
  const app = await open("./MariaDBRegistryProbe.tsx", { platform: "macos", width: 800, height: 700 })
  await app.press("id:verify")
  expect(app.texts()).toContain("MariaDB registry passed")
})
