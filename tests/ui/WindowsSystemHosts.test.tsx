import { expect, open, test } from "nsh/test"

const failed = "System Hosts file failed to save. Please check whether the file exists and whether the file permissions are correct: "
const readFailure = (path: string) => "Failed to read the file " + path + ". Please check whether the file exists and whether the file permissions are correct"

test("a Windows read error uses the host path and an approved save needs no second protected read", async () => {
  const app = await open("./ManualHostsProbe.tsx", {width:960,height:640,platform:"windows"})
  const unreadable = readFailure("D:\\Windows\\System32\\drivers\\etc\\hosts")
  await app.waitFor("text:" + unreadable)
  expect(app.shows("id:hosts-content")).toBe(false)
  await app.press("id:hosts-refresh")
  await app.waitFor("id:hosts-content")
  await app.paste("id:hosts-content", {text:"edit "})
  app.onDialog(() => "Confirm")
  await app.press("id:hosts-save")
  const rejection = failed + "AppHelperError: write denied"
  await app.waitFor("text:" + rejection)
  await app.press("id:hosts-save")
  await app.waitFor("text:" + unreadable + "|" + rejection + "|Success")
  expect(app.value("id:hosts-content")?.includes("edit ")).toBe(true)
  await app.paste("id:hosts-content", {text:"new "})
  await app.press("id:hosts-save")
  await app.waitUntil(() => app.texts().includes("/read/read/first/commit/first/commit/second/commit"))
  await app.paste("id:hosts-content", {text:"withdraw "})
  await app.press("id:hosts-save")
  await app.waitFor("text:" + failed + "AppHelperError: Windows authorization selection was cancelled")
  expect(app.value("id:hosts-content")?.includes("withdraw ")).toBe(true)
  expect(app.texts().includes("/read/read/first/commit/first/commit/second/commit/second/commit")).toBe(true)
})
