import { open, test } from "nsh/test"

test("module dictionaries update at runtime and preserve common and language fallbacks", async () => {
  const app = await open("./LocalizationProbe.tsx", { platform: "macos", width: 640, height: 480 })
  await app.waitFor("text:Save")
  await app.press("id:register")
  await app.waitFor("text:Keep 3")
  await app.waitFor("text:No http block found. / No http block found.")
  await app.press("id:translate")
  await app.waitFor("text:保留 3")
  await app.waitFor("text:English fallback")
  await app.waitFor("text:未找到 http 配置块。 / 未找到 http 配置块。")
  await app.waitFor("text:4 处匹配")
  await app.waitFor("text:会话已结束。")
  await app.waitFor("text:example.unknownKey")
})
