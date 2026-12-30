import { expect, type App } from "nsh/test"

export async function checkConfigurationSearch(app: App) {
  await app.waitFor("text:state disk | disk | 0 | ")
  const before = app.layout("id:review-editor")!
  const overview = app.layout("id:config-overview")!
  await app.press("id:tab-common")
  const search = app.layout("id:config-search")!
  const reload = app.layout("id:config-reload")!
  expect(search.width).toBe(52)
  expect(reload.width).toBe(52)
  expect(reload.x - search.x).toBe(51)
  expect(search.y).toBe(app.layout("id:config-save")!.y)
  await app.press("text:Editing")
  await app.waitUntil(() => app.layout("id:config-reload")!.x === reload.x + 20)
  expect(app.layout("id:config-save")!.y).toBe(search.y)
  await app.press("text:Editing")
  await app.waitUntil(() => app.layout("id:config-reload")!.x === reload.x)
  await app.press("id:config-search")
  await app.waitFor("id:config-find")
  const during = app.layout("id:review-editor")!
  expect(during.x).toBe(before.x)
  expect(during.y).toBe(before.y)
  expect(during.width).toBe(before.width)
  expect(during.height).toBe(before.height)
  const panel = app.layout("id:config-find-panel")!
  expect(panel.y).toBe(before.y)
  expect(panel.x + panel.width).toBe(overview.x + overview.width)
  expect(app.layout("id:config-overview")!.x).toBe(overview.x)
  await app.type("id:config-find", "disk")
  await app.waitFor("text:1 matches")
  for (const [text, count] of [["changed", "0"], ["disk", "1"]]) {
    await app.press("text:External edit")
    await app.press("id:config-reload")
    await app.waitFor("text:state " + text + " | " + text + " | 0 | ")
    await app.waitFor("text:" + count + " matches")
  }
  await app.press("id:config-find-close")
  await app.waitUntil(() => !app.count("id:config-find"))
  expect(app.layout("id:review-editor")!.width).toBe(before.width)
  expect(app.layout("id:review-editor")!.x).toBe(before.x)
  await app.press("text:Newer edit")
  await app.press("id:config-reload")
  await app.waitFor("text:state disk | disk | 0 | ")
}

export async function checkLogSearch(app: App) {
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
  const before = app.layout("id:fixture-log")!
  const overview = app.layout("id:log-overview")!
  await app.press("id:log-find")
  await app.waitFor("id:log-search")
  const during = app.layout("id:fixture-log")!
  expect(during.height).toBe(before.height)
  expect(during.width).toBe(before.width)
  expect(during.x).toBe(before.x)
  expect(during.y).toBe(before.y)
  const panel = app.layout("id:log-find-panel")!
  expect(panel.y).toBe(before.y)
  expect(panel.x + panel.width).toBe(overview.x + overview.width)
  expect(panel.width).toBe(420)
  expect(panel.height).toBe(50)
  for (const label of ["Auto-scroll", "Copy", "error.log"])
    expect(app.texts().includes(label)).toBe(false)
  expect(app.shows("text:Replace all")).toBe(false)
  await app.type("id:log-search", "warn")
  await app.waitFor("text:1 matches")
  await app.press("id:log-find-next")
  await app.press("id:log-find-previous")
  await app.press("id:create")
  await app.press("id:log-refresh")
  await app.waitFor("text:0 matches")
  await app.press("id:append")
  await app.waitFor("text:1 matches")
  await app.press("id:log-tools-close")
  await app.waitFor("id:log-find-panel", { state: "gone" })
  expect(app.layout("id:fixture-log")!.height).toBe(before.height)
  await app.press("id:log-refresh")
  await app.waitFor("text:[warn] 非空日志")
}
