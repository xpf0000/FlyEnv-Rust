import { expect, open, test } from "nsh/test"

test("filter before grouping, assign longest suffix and retain same-name sites", async () => {
  const app = await open("./SiteRowsProbe.tsx", { width: 800, height: 640, platform: "macos" })
  await app.waitFor("text:b0,a1,d2,c0")
  await app.press("id:site-tree-b")
  await app.waitFor("text:b0,c0")
  await app.paste("id:filter", {text: "child"})
  await app.waitFor("text:a0")
  await app.clear("id:filter")
  await app.waitFor("text:b0,c0")
  await app.press("id:site-tree-b")
  await app.waitFor("text:b0,a1,d2,c0")
  await app.hover("id:site-menu-a")
  await app.waitFor("id:site-links-a")
  await app.press("id:site-links-a")
  await app.waitFor("id:site-link-url-4")
  expect(app.value("id:site-link-url-2")).toBe("http://second.test:8080/")
  expect(app.value("id:site-link-url-4")).toBe("https://first.test/")
  await app.press("id:site-links-close")
  await app.waitUntil(() => !app.shows("id:site-links-dialog"))
  expect(app.shows("id:site-mark-d")).toBe(true)
})

test("site URL hover opens a QR preview and allows reaching the download action", async () => {
  const app = await open("./SiteRowsProbe.tsx", { width: 800, height: 640, platform: "macos" })
  const link = "label:http://a.b.test:8080"
  await app.waitFor(link)
  await app.hover(link)
  await app.waitFor("id:url-qr-image")
  await app.hover("id:url-qr-save")
  expect(app.enabled("id:url-qr-save")).toBe(true)
})

test("equal default ports keep separate Nginx and Apache actions and permit copying both", async () => {
  const app = await open("./SiteRowsProbe.tsx", { width: 1200, height: 900, platform: "macos" })
  await app.waitFor("id:site-menu-b")
  await app.press("id:site-menu-b")
  await app.waitFor("id:site-links-b")
  await app.press("id:site-links-b")
  await app.waitFor("id:site-link-url-11")
  for (const i of [0, 2, 4, 6, 8, 10]) {
    expect(app.value("id:site-link-url-" + i)).toBe(app.value("id:site-link-url-" + (i + 1)))
    expect(app.enabled("id:site-link-open-" + i)).toBe(true)
    expect(app.enabled("id:site-link-open-" + (i + 1))).toBe(false)
    expect(app.enabled("id:site-link-copy-" + (i + 1))).toBe(true)
  }
  expect(app.value("id:site-link-url-0")).toBe("http://b.test/")
  expect(app.value("id:site-link-url-11")).toBe("https://second.test/")
})
