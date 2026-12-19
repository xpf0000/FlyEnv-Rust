import { expect, open, test } from "nsh/test"
import { chmodRepresentations } from "../../src/modules/Tools/ChmodCalculator"
import { escapeHtml, unescapeHtml } from "../../src/modules/Tools/EscapeHTML"
import { generateToken } from "../../src/modules/Tools/TokenGenerator"

const symbols = ".,;:!?./-\"'#{([-|\\@)]=}*+"

async function replaceText(app: Awaited<ReturnType<typeof open>>, id: string, text: string) {
  await app.paste(id, { text: " " })
  await app.keyboard.press("mod+a")
  await app.paste(id, { text })
}

test("HTML entities match the original five-entity, single-pass conversion", () => {
  expect(escapeHtml("<>&\"'\n汉字😀")).toBe("&lt;&gt;&amp;&quot;&#39;\n汉字😀")
  expect(escapeHtml("&lt;")).toBe("&amp;lt;")
  expect(unescapeHtml("&amp;lt; &apos; &#x27; &nbsp; &#34; &#39; &quot;")).toBe("&lt; &apos; &#x27; &nbsp; &#34; ' \"")
  expect(unescapeHtml("&LT; &lt &notanentity;")).toBe("&LT; &lt &notanentity;")
  expect(unescapeHtml(escapeHtml("a&中\n😀'"))).toBe("a&中\n😀'")
  expect(escapeHtml("")).toBe("")
  expect(unescapeHtml("")).toBe("")
})

test("HTML cards stay independent, scroll at 800, copy, and retain drafts across pages", async () => {
  const app = await open("./SmallToolsProbe.tsx", { platform: "macos", width: 800, height: 600 })
  const encode = "id:escape-html-encode-"
  const decode = "id:escape-html-decode-"
  expect(app.value(encode + "input")).toBe("<title>FlyEnv</title>")
  expect(app.value(decode + "result")).toBe("<title>FlyEnv</title>")
  expect(app.layout(decode + "card")!.y).toBeGreaterThan(app.layout(encode + "card")!.y)
  await replaceText(app, encode + "input", "<&'\n汉字😀")
  await app.waitUntil(() => app.value(encode + "result") === "&lt;&amp;&#39;\n汉字😀")
  expect(app.value(decode + "result")).toBe("<title>FlyEnv</title>")
  await app.press(encode + "copy")
  await app.waitUntil(() => app.clipboard() === "&lt;&amp;&#39;\n汉字😀")
  await app.scroll("id:escape-html-scroll", 630)
  await replaceText(app, decode + "input", "&amp;lt; &nbsp;")
  await app.waitUntil(() => app.value(decode + "result") === "&lt; &nbsp;")
  await app.press(decode + "copy")
  await app.waitUntil(() => app.clipboard() === "&lt; &nbsp;")
  await app.press("id:open-chmod-calculator")
  await app.press("id:open-escape-html")
  expect(app.value(encode + "result")).toBe("&lt;&amp;&#39;\n汉字😀")
  expect(app.value(decode + "result")).toBe("&lt; &nbsp;")
  await app.setViewport(1280, 800)
  expect(app.layout(decode + "card")!.y).toBe(app.layout(encode + "card")!.y)
})

test("chmod encodes each of the 512 combinations as three octal digits and nine permission characters", () => {
  const symbolic = ["---", "--x", "-w-", "-wx", "r--", "r-x", "rw-", "rwx"]
  for (let combination = 0; combination < 512; combination++) {
    const octal = combination.toString(8).padStart(3, "0")
    const [owner, group, publicMode] = [...octal].map(Number)
    expect(chmodRepresentations({ owner, group, public: publicMode })).toEqual({
      octal, symbolic: symbolic[owner] + symbolic[group] + symbolic[publicMode],
    })
  }
})

test("Chmod table updates both formats, copies the command, and resets on reopen", async () => {
  const app = await open("./SmallToolsProbe.tsx", { platform: "macos", width: 800, height: 800 })
  await app.press("id:open-chmod-calculator")
  expect(app.value("id:chmod-command")).toBe("chmod 000 path")
  expect(app.texts()).toContain("---------")
  for (const field of ["owner-read", "owner-write", "owner-execute", "group-read", "group-execute", "public-read"]) {
    await app.press("id:chmod-" + field)
  }
  expect(app.value("id:chmod-command")).toBe("chmod 754 path")
  expect(app.texts()).toContain("rwxr-xr--")
  await app.press("id:chmod-copy")
  await app.waitUntil(() => app.clipboard() === "chmod 754 path")
  await app.press("id:open-escape-html")
  await app.press("id:open-chmod-calculator")
  expect(app.value("id:chmod-command")).toBe("chmod 000 path")
  expect(app.texts()).toContain("---------")
})

test("Token generation accepts both original length limits and uses only enabled groups", () => {
  const onlySymbols = { uppercase: false, lowercase: false, numbers: false, symbols: true }
  for (const length of [1, 512]) {
    const token = generateToken(length, onlySymbols)
    expect(token.length).toBe(length)
    expect([...token].every(ch => symbols.includes(ch))).toBe(true)
  }
  expect(generateToken(512, { ...onlySymbols, symbols: false })).toBe("")
})

test("Token switches, refresh, copy, and page lifecycle follow the original", async () => {
  const app = await open("./SmallToolsProbe.tsx", { platform: "macos", width: 800, height: 800 })
  await app.press("id:open-TokenGenerator")
  const token = () => app.value("id:token-result") ?? ""
  await app.waitUntil(() => /^[A-MO-Za-mo-z0-9]{64}$/.test(token()))
  const initial = token()
  await app.press("id:token-refresh")
  await app.waitUntil(() => token() !== initial && token().length === 64)
  await app.press("id:token-copy")
  await app.waitUntil(() => app.clipboard() === token())

  for (const group of ["uppercase", "lowercase", "numbers"]) await app.press("id:token-" + group)
  await app.waitUntil(() => token() === "")
  await app.press("id:token-copy")
  await app.waitUntil(() => app.clipboard() === "")
  await app.press("id:token-refresh")
  expect(token()).toBe("")
  await app.press("id:token-symbols")
  await app.waitUntil(() => token().length === 64)
  expect([...token()].every(ch => symbols.includes(ch))).toBe(true)
  const beforeReopen = token()
  await app.press("id:open-chmod-calculator")
  await app.press("id:open-TokenGenerator")
  await app.waitUntil(() => token() !== beforeReopen && token().length === 64)
  expect([...token()].every(ch => symbols.includes(ch))).toBe(true)
})
