import { TextView } from "nsh/base"
import { expect, open, test } from "nsh/test"
import { parseMarkdown } from "../../src/components/UI/Markdown"
import { normalizeMarkdownTables } from "../../src/components/UI/MarkdownTables"
import { gitCheatsheetMarkdown } from "../../src/modules/Tools/Cheatsheets"
import gitHighlights from "../../src/modules/Tools/reference/git-highlights.json"
import type { TextViewBlock } from "nsh/base"

test("repairs generic Markdown tables without touching code or following blocks", () => {
  const table = "Name | Note | Count\n:---|:---:|---:\n`foo\\|bar` | **Example** | 7"
  const indented = table.split("\n").map(line => "    " + line).join("\n")
  const fenced = "````markdown\n```\n" + table + "\n```\n````"
  const listFence = "- ```text\n" + table.split("\n").map(line => "  " + line).join("\n") + "\n  ```"
  const indentedMarker = "```text\n    ```\n" + table + "\n```"
  const following = "## Next section\n\nA pipe | in a paragraph"
  const source = [fenced, indented, indentedMarker, listFence, table, following].join("\n\n")
  const normalized = normalizeMarkdownTables(source)
  expect(normalized.startsWith(fenced + "\n\n" + indented)).toBe(true)
  expect(normalized).toContain(indentedMarker)
  expect(normalized).toContain(listFence)
  expect(normalized.endsWith(following)).toBe(true)
  expect(normalizeMarkdownTables(normalized)).toBe(normalized)
  const result = parseMarkdown(source)
  expect(result.blocks.map(block => block.type)).toEqual(["codeBlock", "codeBlock", "codeBlock", "list", "table", "heading", "paragraph"])
  const list = result.blocks[3]
  if (list.type !== "list") throw new Error("Missing list")
  expect(list.items[0]?.children[0]).toMatchObject({ type: "codeBlock", code: table })
  expect(normalizeMarkdownTables("<pre>\n\n" + table + "\n</pre>")).toBe("<pre>\n\n" + table + "\n</pre>")
  const parsed = result.blocks[4]
  if (parsed.type !== "table") throw new Error("Missing table")
  expect(parsed.rows?.[0].map(cell => cell.content)).toEqual([
    [{ type: "code", code: "foo|bar" }],
    [{ type: "strong", content: [{ type: "text", text: "Example" }] }],
    [{ type: "text", text: "7" }],
  ])
})

test("honors plain link and image preview policies", () => {
  const markdown = "[text](https://example.invalid)\n\n![description](https://example.invalid/image.png)"
  const document = parseMarkdown(markdown, { links: false })
  expect(document.blocks).toEqual([
    { type: "paragraph", content: [{ type: "text", text: "text" }] },
    { type: "paragraph", content: [{ type: "text", text: "description" }] },
  ])
  const raw = '<img src="https://example.invalid/image.png" alt="Raw HTML">'
  expect(TextView.plainText(parseMarkdown(raw))).toBe(raw)
})

test("preserves the exact code in both Git memos including Shiki spans", () => {
  function codeBlocks(blocks: TextViewBlock[]): string[] {
    return blocks.flatMap(block => {
      if (block.type === "codeBlock") return [block.code]
      if (block.type === "list") return block.items.flatMap(item => codeBlocks(item.children))
      return []
    })
  }
  const highlights: Record<string, { text: string }[]> = gitHighlights
  for (const language of ["en", "vi"]) {
    const codes = codeBlocks(parseMarkdown(gitCheatsheetMarkdown(language)).blocks)
    expect(codes.length).toBe(78)
    for (const code of codes) expect(highlights[code]?.map(run => run.text).join("")).toBe(code)
  }
  const example = parseMarkdown("```sh\n  first\n\n# comment\nsecond\n```")
  expect(TextView.plainText(example)).toBe("  first\n\n# comment\nsecond")
})

test("aligns nested Markdown lists without hiding task checkboxes", async () => {
  const app = await open("./MarkdownListProbe.tsx", { platform: "macos", width: 800, height: 600 })
  await app.waitFor("text:Parent")
  const doc = app.layout("id:list-document")!
  expect(app.layout("text:Parent")!.x - doc.x).toBe(32)
  expect(app.layout("text:Child")!.x - doc.x).toBe(64)
  expect(app.layout("text:Numbered")!.x - doc.x).toBe(32)
  expect(app.count("text:•")).toBe(0)
  expect(app.count("text:◦")).toBe(0)
  expect(app.count("text:7.")).toBe(0)
  expect(app.shows("role:checkbox[To do]")).toBe(true)
  expect(app.shows("role:checkbox[Complete]")).toBe(true)
})

test("uses one copy button per Git code block and copies all of its lines", async () => {
  const app = await open("../../App.tsx")
  await app.setViewport(1200, 800)
  await app.waitUntil(() => app.shows("id:onboarding-all") || app.shows("id:sidebar"))
  if (app.shows("id:onboarding-all")) await app.press("id:onboarding-all")
  await app.scroll("id:sidebar", 5000)
  await app.press("id:nav-tools")
  await app.press("id:tools-open-git-cheatsheet")
  const copy = "id:markdown-copy-code-3"
  await app.waitFor(copy)
  expect(app.count(copy)).toBe(1)
  expect(app.layout("id:markdown-code-block-3")?.height).toBe(64)
  await app.press(copy)
  await app.waitUntil(() => app.clipboard() === 'git config --global user.name "[name]"\ngit config --global user.email "[email]"')
  await app.waitFor("text:Copied")
  await app.press("id:markdown-copy-code-11-3-2")
  await app.waitUntil(() => app.clipboard() ===
    "git checkout [branch-name]\n# Or with 'switch' (Git 2.23+):\ngit switch [branch-name]")
}, 40_000)
