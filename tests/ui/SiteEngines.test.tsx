import { expect, open, test } from "nsh/test"

test("only cold, visible services are batched, stale replies cannot override a newer scope", async () => {
  const app = await open("./SiteEnginesProbe.tsx", {width: 1100, height: 700, platform: "macos"})
  await app.waitFor("text:shown nginx")
  await app.press("id:load")
  await app.waitFor("text:events caddy+apache")
  await app.press("id:hide")
  await app.waitFor("text:events caddy+apache,caddy")
  await app.press("id:last")
  await app.waitFor("text:shown nginx,caddy")
  await app.press("id:last")
  await app.waitFor("text:events caddy+apache,caddy,answer,late")
  expect(app.texts().includes("shown nginx,caddy")).toBe(true)
  await app.press("id:ready")
  await app.waitFor("text:shown nginx,apache,caddy")
  await app.press("id:leave")
  await app.waitFor("text:shown nginx,apache")
})

test("leaving a site with discovery in progress invalidates later answers", async () => {
  const app = await open("./SiteEnginesProbe.tsx", {width: 1100, height: 700, platform: "macos"})
  await app.press("id:load")
  await app.press("id:leave")
  await app.press("id:last")
  await app.waitFor("text:events caddy+apache,late")
  expect(app.texts().includes("shown nginx")).toBe(true)
})

test("manual log selection wins over a late saved choice", async () => {
  const app = await open("./SiteEnginesProbe.tsx", {width: 1100, height: 700, platform: "macos"})
  await app.press("id:load")
  await app.press("id:log")
  await app.waitFor("id:site-log-apache-error")
  await app.press("id:site-log-apache-error")
  await app.waitFor("text:events caddy+apache,answer")
  await app.wait(300)
  expect(app.value("id:site-log-editor")).toBe("apache-error")
})
