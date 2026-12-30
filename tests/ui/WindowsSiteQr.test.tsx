import { expect, open, test } from "nsh/test"

test("Windows downloads the displayed site and revision without enabling Finder", async () => {
  const app = await open("./SiteRowsProbe.tsx", { width: 1200, height: 800, platform: "windows" })
  const url = "http://a.b.test:8080"
  await app.waitFor("label:" + url)
  await app.hover("label:" + url)
  await app.waitFor("id:url-qr-image")
  await app.waitFor("text:load a 1 " + url)
  await app.hover("id:url-qr-save")
  await app.press("id:url-qr-save")
  await app.waitFor("text:save a 1 " + url)
  await app.hover("id:site-menu-a")
  await app.waitFor("id:site-links-a")
  expect(app.count("id:site-reveal-a")).toBe(0)
})
