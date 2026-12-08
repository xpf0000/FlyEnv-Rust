import { open, test } from "nsh/test"

test("notifications preserve history, domain error details and reactive translation", async () => {
  const app = await open("./NotificationProbe.tsx", { platform: "macos", width: 700, height: 400 })
  await app.press("id:history")
  await app.waitFor("text:60 | info | 60 | 1")
  await app.press("id:error")
  await app.waitFor("text:The configured port is in use. · bind() failed | error | 60 | 2")
  await app.press("id:raw")
  await app.waitFor("text:Operation failed · unstructured | error | 60 | 3")
  await app.press("id:params")
  await app.waitFor("text:Homebrew command exited with code 17. | info | 60 | 4")
  await app.press("id:translate")
  await app.waitFor("text:Homebrew 命令已退出，退出码 17。 | info | 60 | 4")
  await app.press("id:dismiss")
  await app.waitFor("text:dismissed | info | 60 | 4")
})
