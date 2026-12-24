import { expect, open, test } from "nsh/test"

test("configuration search switches to code and reload uses the document", async () => {
  const app = await open("./ConfigActionsReviewProbe.tsx", { platform: "macos", width: 800, height: 600 })
  await app.waitFor("text:state disk | disk | 0 | ")
  await app.press("id:tab-common")
  const search = app.layout("id:config-search")!
  const reload = app.layout("id:config-reload")!
  expect(search.width).toBe(52)
  expect(reload.width).toBe(52)
  expect(reload.x - search.x).toBe(51)
  expect(search.y).toBe(app.layout("id:config-save")!.y)
  await app.press("id:config-search")
  await app.waitFor("id:config-find")
  await app.type("id:config-find", "disk")
  await app.waitFor("text:1 matches")
  await app.press("text:Newer edit")
  await app.press("id:config-reload")
  await app.waitFor("text:state disk | disk | 0 | ")
})

test("log tools stay joined and disabled until a file exists", async () => {
  const app = await open("./LogReaderProbe.tsx", { platform: "macos", width: 800, height: 600 })
  await app.waitFor("text:No Logs")
  expect(app.count("id:log-refresh")).toBe(1)
  expect(app.enabled("id:log-find")).toBe(false)
  expect(app.enabled("id:log-refresh")).toBe(false)
  const search = app.layout("id:log-find")!
  const refresh = app.layout("id:log-refresh")!
  expect(search.width).toBe(52)
  expect(refresh.width).toBe(52)
  expect(refresh.x - search.x).toBe(51)
  expect(search.y).toBe(app.layout("id:log-reveal")!.y)
  await app.press("id:append")
  await app.waitFor("text:[warn] 非空日志")
  await app.press("id:log-find")
  await app.waitFor("id:log-search")
  await app.type("id:log-search", "warn")
  await app.press("id:log-refresh")
  await app.waitFor("text:[warn] 非空日志")
})
