import { checkLogSearch } from "./FileSearchChecks"
import { configColors, configSyntax } from "../../src/components/Conf/Highlight"
import { expect, open, test } from "nsh/test"
import { logDecorations } from "../../src/components/Log/Ini"

test("an empty file keeps its editor and file actions, then follows new content", async () => {
  const app = await open("./LogReaderProbe.tsx", { platform: "macos", width: 900, height: 600 })
  await app.waitFor("text:No Logs")
  await app.waitFor("id:fixture-log")
  await app.waitFor("id:log-overview")
  const rail = app.layout("id:log-overview")!
  const editor = app.layout("id:fixture-log")!
  const expected = 8 + Math.floor((editor.width + rail.width - 96) / (16 * .56 + 1))
  expect(Math.abs(rail.width - expected)).toBeLessThan(2)
  expect(Math.abs(rail.x - editor.x - editor.width)).toBeLessThan(2)
  await app.paste("id:fixture-log", { text: "attempted edit" })
  expect(app.texts()).toContain("No Logs")
  for (const id of ["log-reveal", "log-refresh", "log-clear"])
    expect(app.accessibility("id:" + id)?.disabled).toBe(true)
  await app.press("id:create")
  await app.waitUntil(() => !app.texts().includes("No Logs"))
  await app.waitFor("id:fixture-log")
  await app.waitFor("id:log-overview")
  const commands = ["log-reveal", "log-refresh", "log-clear"]
  for (const id of commands) {
    expect(app.accessibility("id:" + id)?.disabled).toBe(false)
    expect(app.layout("id:" + id)?.width).toBe(52)
  }
  expect(app.shows("id:log-tools")).toBe(false)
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
  await app.press("id:log-tools-close")
  await app.waitFor("id:log-search", { state: "gone" })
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


test("dragging the log overview scrolls a read-only editor with real soft wrapping", async () => {
  const app = await open("./LogReaderProbe.tsx", { platform: "macos", width: 900, height: 600 })
  await app.press("id:load-wrapped")
  await app.waitFor("id:fixture-log")
  await app.waitFor("id:log-overview")
  await app.waitUntil(() => app.texts().some(text => text.includes("fixture-339")))
  const first = () => Number(app.accessibility("id:log-overview")?.value?.match(/\d+/)?.[0] ?? 0)
  expect(first()).toBeGreaterThan(300)
  await app.press("id:log-overview", { position: { x: 8, y: 1 } })
  await app.waitUntil(() => first() === 1)
  await app.hover("id:log-overview")
  await app.waitFor("id:log-overview-thumb")
  await app.drag("id:log-overview-thumb", { y: 125 })
  await app.waitUntil(() => first() > 35)
  expect(app.texts().some(text => text.includes("fixture-0"))).toBe(false)
  await app.drag("id:log-overview-thumb", { y: -125 })
  await app.waitUntil(() => first() <= 3)
  expect(app.texts().some(text => text.includes("fixture-0"))).toBe(true)
})


test("a single wrapped log line can scroll within the same logical line", async () => {
  const app = await open("./LogReaderProbe.tsx", { platform: "macos", width: 900, height: 600 })
  await app.press("id:long-line")
  await app.waitFor("id:log-overview")
  await app.hover("id:log-overview")
  await app.waitFor("id:log-overview-thumb")
  const top = () => app.layout("id:log-overview-thumb")?.y ?? -1
  const trackTop = app.layout("id:log-overview")!.y
  await app.waitUntil(() => top() > trackTop + 180)
  await app.press("id:log-overview", { position: { x: 8, y: 1 } })
  await app.waitUntil(() => top() >= trackTop && top() < trackTop + 10)
  const initial = top()
  await app.drag("id:log-overview-thumb", { y: 110 })
  await app.waitUntil(() => top() > initial + 80)
  await app.press("id:log-overview", { position: { x: 12, y: 230 } })
  await app.waitUntil(() => top() > initial + 180)
  expect(app.accessibility("id:log-overview")?.value?.match(/\d+/g)).toEqual(["1", "1"])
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


test("configuration preserves language tokens and nested blocks across editor themes", () => {
  const range = { start: { line: 0, column: 0 }, end: { line: 1, column: 80 } }
  for (const language of ["yaml", "xml", "toml"]) {
    expect(configSyntax(language, "auto", "dark")).toBe("native")
    expect(configSyntax(language, "hc-light", "light")).toBe("native")
    expect(configSyntax(language, "vs-dark", "light")).toBe(language)
    expect(configSyntax(language, "vs-light", "dark")).toBe(language)
  }
  const marks = (mode: string, ...lines: string[]) => configColors(lines, range, mode).map(m => m.class)
  expect(marks("ini", "events {", "}")).toEqual(["text-log-bracket", "text-log-bracket"])
  expect(marks("xml", '<Server port="8080">')).toEqual(["text-log-section", "text-log-key", "text-log-string"])
  expect(marks("yaml", "[a,b]", "enabled: true")).toEqual(["text-log-key", "text-log-number"])
  expect(marks("toml", 'path = "file#1" # test')).toEqual(["text-log-key", "text-log-string", "text-log-comment"])
})

test("log tools stay joined and disabled until a file exists", async () => {
  const app = await open("./LogReaderProbe.tsx", { platform: "macos", width: 800, height: 600 })
  await checkLogSearch(app)
})
