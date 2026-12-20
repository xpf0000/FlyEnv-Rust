import { expect, open, test } from "nsh/test"

test("RSA retries after failure and ignores a superseded response", async () => {
  const app = await open("./RsaProbe.tsx", { platform: "macos", width: 800, height: 800 })
  await app.waitFor("text:Could not generate the key pair. Try refreshing.")
  expect(app.value("id:rsa-publicKey")).toBe("")
  expect(app.value("id:rsa-privateKey")).toBe("")
  await app.press("id:rsa-refresh")
  await app.waitFor("text:started 2")
  await app.press("id:rsa-refresh")
  await app.press("id:rsa-refresh")
  await app.waitFor("text:canceled 2")
  await app.waitUntil(() => app.value("id:rsa-publicKey") === "public-3")
  await app.wait(1200)
  expect(app.value("id:rsa-publicKey")).toBe("public-3")
  expect(app.value("id:rsa-privateKey")).toBe("private-3")
})
