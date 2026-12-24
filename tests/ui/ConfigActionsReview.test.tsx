import { checkConfigurationSearch } from "./FileSearchChecks"
import { expect, open, test } from "nsh/test"

test("configuration exchange shares a draft and discards obsolete picker replies", async () => {
  const app = await open("./ConfigActionsReviewProbe.tsx", {
    platform: "macos",
    width: 960,
    height: 640,
  })
  await app.waitFor("text:state disk | disk | 0 | ")
  await app.press("id:config-save")
  await app.keyboard.press("mod+s")
  await app.waitFor("text:state disk | disk | 0 | ")
  await app.press("id:config-default")
  await app.waitFor("text:state template | disk | 0 | ")
  await app.press("id:config-import")
  expect(app.enabled("id:config-save")).toBe(false)
  await app.keyboard.press("mod+s")
  await app.waitFor("text:state template | disk | 0 | ")
  await app.press("text:Newer edit")
  await app.press("text:Finish import")
  await app.waitFor("text:state newer | disk | 0 | ")
  await app.press("id:config-import")
  await app.press("text:Switch page")
  await app.press("text:Finish import")
  await app.press("text:Switch page")
  await app.waitFor("text:state newer | disk | 0 | ")
  await app.press("id:config-import")
  await app.press("text:Cancel import")
  await app.waitFor("text:state newer | disk | 0 | ")
  await app.press("id:config-import")
  await app.press("text:Finish import")
  await app.waitFor("text:state imported | disk | 0 | ")
  await app.press("id:config-save")
  await app.waitFor("text:state imported | imported | 1 | ")
  await app.press("text:Newer edit")
  await app.press("id:tab-common")
  await app.press("text:Incomplete field")
  await app.press("id:config-import")
  await app.press("text:Incomplete field")
  await app.press("text:Finish import")
  await app.press("id:tab-code")
  await app.press("text:Remove source")
  await app.press("id:config-export")
  await app.waitFor("text:state newer | imported | 1 | main.conf=newer")
  expect(app.enabled("id:config-save")).toBe(true)
})

test("configuration search switches to code and reload uses the document", async () => {
  const app = await open("./ConfigActionsReviewProbe.tsx", { platform: "macos", width: 800, height: 600 })
  await checkConfigurationSearch(app)
})
