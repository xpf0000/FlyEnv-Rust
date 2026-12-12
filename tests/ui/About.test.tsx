import { expect, open, test } from "nsh/test"
import metadata from "../../nsh.json"

test("About uses build metadata and opens only the activated FlyEnv destination", async () => {
  const app = await open("./AboutProbe.tsx", { platform: "macos", width: 860, height: 640 })
  await app.waitFor("text:Version " + metadata.version)
  expect(app.openedUrls()).toEqual([])

  await app.press("id:about-home")
  await app.press("id:about-repository")
  await app.press("id:about-support")
  expect(app.openedUrls()).toEqual([
    "https://flyenv.com",
    "https://github.com/xpf0000/FlyEnv",
    "https://flyenv.com/license.html",
  ])
})
