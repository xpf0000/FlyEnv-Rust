import { TextView, type TextViewBlock } from "nsh/base"
import { expect, open, test } from "nsh/test"
import { regexCheatsheetDocument } from "../../src/modules/Tools/Cheatsheets"

test("keeps all nine reference tables and their two columns", () => {
  const document = regexCheatsheetDocument()
  const tables = document.blocks.filter(block => block.type === "table")
  expect(tables.map(table => table.rows?.length)).toEqual([10, 5, 4, 12, 2, 6, 3, 5, 3])
  for (const table of tables) {
    expect(table.head.map(cell => cell.content)).toEqual([
      [{ type: "text", text: "Expression" }], [{ type: "text", text: "Description" }],
    ])
    expect(table.rows?.every(row => row.length === 2)).toBe(true)
  }
  expect(tables[1].rows?.[0][0].content).toEqual([{ type: "code", code: " " }])
  expect(tables[3].rows?.[3][0].content).toEqual([{ type: "code", code: "|" }])
  expect(tables[7].rows?.[0][0].content).toEqual([{ type: "code", code: "foo|bar" }])
  expect(TextView.plainText(document)).toContain("(foo)bar\\1")
})

test("keeps the original heading hierarchy, nested notes and two references", () => {
  const { blocks } = regexCheatsheetDocument()
  expect(blocks.flatMap(block => block.type === "heading"
    ? [[block.level, TextView.plainText({ blocks: [block] })]] : [])).toEqual([
    [3, "Normal characters"], [3, "Whitespace characters"], [3, "Character set"],
    [3, "Characters that require escaping"], [4, "Outside a character set"],
    [4, "Inside a character set"], [3, "Quantifiers"], [3, "Boundaries"],
    [3, "Matching"], [3, "Grouping and capturing"], [2, "References and tools"],
  ])
  const lists = (items: TextViewBlock[]): number[] => items.flatMap(block => block.type === "list"
    ? [block.items.length, ...block.items.flatMap(item => lists(item.children))] : [])
  expect(lists(blocks)).toEqual([3, 2, 1, 1, 3, 2, 3, 2])
  const references = blocks.at(-1)
  expect(references?.type).toBe("list")
  if (references?.type !== "list") throw new Error("Missing references list")
  expect(references.items.flatMap(item => item.children.flatMap(block =>
    block.type === "paragraph" ? block.content : []))).toEqual([
    { type: "link", url: "https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Regular_Expressions",
      content: [{ type: "text", text: "MDN" }] },
    { type: "link", url: "https://leaverou.github.io/regexplained/",
      content: [{ type: "text", text: "RegExplained" }] },
  ])
})

test("routes only reference activations to the host", async () => {
  const app = await open("../../App.tsx")
  await app.setViewport(1200, 800)
  await app.scroll("id:sidebar", 5000)
  await app.press("id:nav-tools")
  await app.press("id:tools-open-regex-cheatsheet")
  const phrase = "text:any character excluding a newline or carriage return"
  await app.waitFor(phrase)
  await app.drag(phrase, { x: 0 })
  expect(app.openedUrls()).toEqual([])
  await app.paste("id:tools-search", { text: "" })
  await app.scroll("id:tools-regex-cheatsheet", 5500)
  const doc = app.layout("id:regex-cheatsheet-document")!
  const mdn = app.layout("role:link[MDN]")!
  const explained = app.layout("role:link[RegExplained]")!
  expect(mdn.x - doc.x).toBe(32)
  expect(explained.y - mdn.y).toBe(36)
  const tabsToSecondLink = app.shows("id:tools-detail-header") ? 4 : 3
  for (let i = 0; i < tabsToSecondLink; i++) await app.keyboard.press("tab")
  await app.keyboard.press("return")
  await app.waitUntil(() => app.openedUrls().length === 1)
  await app.press("role:link[MDN]")
  expect(app.openedUrls()).toEqual([
    "https://leaverou.github.io/regexplained/",
    "https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Regular_Expressions",
  ])
}, 40_000)
