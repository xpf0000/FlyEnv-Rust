import { expect, open, test } from "nsh/test"

const binaryMd5 = "10010000000000010101000010011000001111001101001001001111101100001101011010010110001111110111110100101000111000010111111101110010"

async function replaceText(app: Awaited<ReturnType<typeof open>>, text: string) {
  await app.paste("id:hash-text-input", { text })
  await app.keyboard.press("mod+a")
  await app.paste("id:hash-text-input", { text })
}

test("Hash Text clears stale values, ignores old replies, retries failures and copies the chosen encoding", async () => {
  const app = await open("./HashTextProbe.tsx", { platform: "macos", width: 800, height: 900 })
  await app.waitFor("id:hash-text-input")
  await app.waitUntil(() => app.value("id:hash-text-result-md5") === "d41d8cd98f00b204e9800998ecf8427e")

  await replaceText(app, "abc")
  await app.waitUntil(() => app.value("id:hash-text-result-md5") === "900150983cd24fb0d6963f7d28e17f72")
  await app.press("id:hash-text-encoding")
  await app.press("role:option[Base64 (base 64)]")
  await app.press("id:hash-text-copy-md5")
  await app.waitUntil(() => app.clipboard() === "kAFQmDzST7DWlj99KOF/cg==")
  await app.waitFor("text:success")

  await app.press("id:hash-text-encoding")
  await app.press("role:option[Binary (base 2)]")
  expect(app.value("id:hash-text-result-md5")).toBe(binaryMd5)

  await replaceText(app, "slow")
  await app.waitUntil(() => app.value("id:hash-text-input") === "slow")
  await app.waitFor("text:slow-started")
  await app.waitUntil(() => app.value("id:hash-text-result-md5") === "")
  expect(app.accessibility("id:hash-text-copy-md5")?.disabled).toBe(true)
  await replaceText(app, "abc")
  await app.waitUntil(() => app.value("id:hash-text-result-md5") === binaryMd5)
  await app.press("id:hash-text-release-slow")
  await app.waitFor("text:slow-complete")
  expect(app.value("id:hash-text-result-md5")).toBe(binaryMd5)

  await replaceText(app, "fail")
  await app.waitFor("text:Unable to calculate text digests")
  expect(app.value("id:hash-text-result-md5")).toBe("")
  expect(app.accessibility("id:hash-text-copy-md5")?.disabled).toBe(true)
  await expect(app.press("id:hash-text-copy-md5")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" })
  await app.press("id:hash-text-encoding")
  await app.press("role:option[Hexadecimal (base 16)]")
  await app.press("id:hash-text-retry")
  await app.waitUntil(() => app.value("id:hash-text-result-md5") === "fail-MD5")
})
