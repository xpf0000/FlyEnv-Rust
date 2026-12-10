import { expect, open, test } from "nsh/test"
import { logDecorations } from "../../src/components/Log/Ini"

test("an empty file keeps its editor and file actions, then follows new content", async () => {
  const app = await open("./LogReaderProbe.tsx", { platform: "macos", width: 900, height: 540 })
  await app.waitFor("text:No Logs")
  await app.waitFor("id:fixture-log")
  await app.waitFor("id:log-overview")
  await app.paste("id:fixture-log", { text: "attempted edit" })
  expect(app.texts()).toContain("No Logs")
  for (const id of ["log-reveal", "log-refresh", "log-clear"])
    expect(app.accessibility("id:" + id)?.disabled).toBe(true)
  await app.press("id:create")
  await app.waitUntil(() => !app.texts().includes("No Logs"))
  await app.waitFor("id:fixture-log")
  await app.waitFor("id:log-overview")
  for (const id of ["log-reveal", "log-refresh", "log-clear"])
    expect(app.accessibility("id:" + id)?.disabled).toBe(false)
  await app.press("id:log-reveal")
  await app.waitFor("text:Revealed error.log")
  await app.press("id:append")
  await app.waitFor("text:[warn] 非空日志")
  await app.press("id:log-refresh")
  await app.waitFor("text:[warn] 非空日志")
  await app.press("id:deny")
  await app.waitFor("text:Error: Read denied")
  await app.waitUntil(() => !app.shows("id:fixture-log"))
  await app.press("id:deny")
  await app.waitFor("id:fixture-log")
  await app.keyboard.press("mod+f")
  await app.waitFor("id:log-search")
  await app.press("id:log-tools")
  app.onDialog(() => "Cancel")
  await app.press("id:log-clear")
  await app.waitFor("text:[warn] 非空日志")
  app.onDialog(() => "Confirm")
  await app.press("id:log-clear")
  await app.waitFor("text:Truncated error.log")
  await app.waitFor("id:fixture-log")
  await app.press("id:remove")
  await app.waitFor("text:No Logs")
})


test("visible INI decorations use logical lines and UTF-16 columns", () => {
  const lines = ["ignored", '測🟢 42 [warn] "3" 1', " ; comment", "[section]", "port = 8000"]
  const marks = logDecorations(lines, { start: { line: 1, column: 4 }, end: { line: 4, column: 11 } })
  const spans = marks.map(({ range, class: color }) => [
    lines[range.start.line].slice(range.start.column, range.end.column), color,
  ])
  expect(spans).toEqual([
    ["42", "text-log-number"], ["[", "text-log-bracket"], ["]", "text-log-bracket"],
    ['"3"', "text-log-string"], ["1", "text-log-number"], [" ; comment", "text-log-comment"],
    ["section", "text-log-section"], ["[", "text-log-bracket"], ["]", "text-log-bracket"],
    ["port", "text-log-key"], ["8000", "text-log-number"],
  ])
})
