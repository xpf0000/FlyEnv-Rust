import { expect, open, test } from "nsh/test"

test("site editor parses URL ports before any explicit port override", async () => {
  const app = await open("./SiteEditorProbe.tsx", { width: 1000, height: 800, platform: "macos" })
  await app.waitFor("id:site-name")
  await app.paste("id:site-name", { text: "http://hello.test:18083/index.html" })
  expect(app.value("id:site-http-port")).toBe("18083")
  await app.paste("id:site-mark", { text: "Probe comment" })
  await app.paste("id:site-alias", { text: "api.test\nextra.test" })
  await app.clear("id:site-http-port")
  await app.paste("id:site-http-port", { text: "18084" })
  await app.press("id:site-save")
  await app.waitFor("text:hello.test|18084|api.test\nextra.test|Probe comment")
  await app.press("id:site-extra-web")
  await app.press("id:site-proxy-add")
  expect(app.value("id:site-proxy-path-0")).toBe("/")
  expect(app.value("id:site-proxy-url-0")).toBe("http://127.0.0.1:3000")
})
