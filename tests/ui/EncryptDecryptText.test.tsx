import { expect, open, test } from "nsh/test"

test("Encrypt Decrypt Text keeps independent inputs, algorithm selectors and decrypt output", async () => {
  const app = await open("./EncryptDecryptTextProbe.tsx", { platform: "macos", width: 800, height: 900 })
  await app.waitFor("id:encrypt-decrypt-text-encrypt-input")
  await app.waitUntil(() => app.value("id:encrypt-decrypt-text-decrypt-output") === "")
  expect(app.texts()).toContain("Encrypt/Decrypt String")

  await app.paste("id:encrypt-decrypt-text-encrypt-input", { text: "abc" })
  await app.keyboard.press("mod+a")
  await app.paste("id:encrypt-decrypt-text-encrypt-input", { text: "abc" })
  await app.paste("id:encrypt-decrypt-text-encrypt-secret", { text: "key" })
  await app.keyboard.press("mod+a")
  await app.paste("id:encrypt-decrypt-text-encrypt-secret", { text: "key" })
  await app.waitUntil(() => app.value("id:encrypt-decrypt-text-encrypt-output") === "U2FsdGVkX18AAQIDBAUGB5M=")

  await app.paste("id:encrypt-decrypt-text-decrypt-input", { text: "U2FsdGVkX18AAQIDBAUGB5M=" })
  await app.keyboard.press("mod+a")
  await app.paste("id:encrypt-decrypt-text-decrypt-input", { text: "U2FsdGVkX18AAQIDBAUGB5M=" })
  await app.paste("id:encrypt-decrypt-text-decrypt-secret", { text: "key" })
  await app.keyboard.press("mod+a")
  await app.paste("id:encrypt-decrypt-text-decrypt-secret", { text: "key" })
  await app.waitUntil(() => app.value("id:encrypt-decrypt-text-decrypt-output") === "abc")

  await app.press("id:encrypt-decrypt-text-encrypt-algorithm")
  await app.press("role:option[RC4]")
  expect(app.value("id:encrypt-decrypt-text-encrypt-output")).toBe("encrypted-RC4")
  await app.press("id:encrypt-decrypt-text-encrypt-secret-clear")
  expect(app.value("id:encrypt-decrypt-text-encrypt-secret")).toBe("")

  expect(app.layout("id:encrypt-decrypt-text-decrypt-card")!.y).toBeGreaterThan(
    app.layout("id:encrypt-decrypt-text-encrypt-card")!.y,
  )
  await app.paste("id:encrypt-decrypt-text-encrypt-input", { text: "failure" })
  await app.keyboard.press("mod+a")
  await app.paste("id:encrypt-decrypt-text-encrypt-input", { text: "failure" })
  await app.waitUntil(() => app.value("id:encrypt-decrypt-text-encrypt-input") === "failure")
  await app.waitFor("text:Unable to encrypt text")
  const requestsBeforeRetry = Number(app.texts().find(value => /^\d+$/.test(value)))
  await app.press("id:encrypt-decrypt-text-encrypt-retry")
  await app.waitUntil(() => app.texts().includes(String(requestsBeforeRetry + 1)))

  await app.setViewport(1280, 800)
  expect(app.layout("id:encrypt-decrypt-text-decrypt-card")!.y).toBe(
    app.layout("id:encrypt-decrypt-text-encrypt-card")!.y,
  )
  const content = app.layout("id:encrypt-decrypt-text-scroll")!
  const encrypt = app.layout("id:encrypt-decrypt-text-encrypt-card")!
  const decrypt = app.layout("id:encrypt-decrypt-text-decrypt-card")!
  expect(Math.abs(encrypt.x - content.x)).toBeLessThan(1)
  expect(Math.abs(decrypt.x + decrypt.width - content.x - content.width)).toBeLessThan(1)
  await app.setViewport(800, 900)
  await app.press("id:encrypt-decrypt-text-test-zh-dark")
  await app.waitFor("text:加密/解密文本")
})
