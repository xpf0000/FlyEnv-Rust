// Run with the pinned FlyEnv checkout's installed dependencies.
import { readFile, writeFile } from "node:fs/promises"
import { createRequire } from "node:module"
import { resolve } from "node:path"

const original = resolve(process.argv[2] ?? "../FlyEnv")
const requireOriginal = createRequire(resolve(original, "package.json"))
const { default: markdownIt } = await import(requireOriginal.resolve("markdown-it"))
const { createHighlighter } = await import(requireOriginal.resolve("shiki"))
const markdown = markdownIt({ html: false, linkify: true, typographer: true })
const highlighter = await createHighlighter({ themes: ["github-dark"], langs: ["bash", "shell"] })
const blocks = {}
try {
  for (const language of ["en", "vi"]) {
    const memo = JSON.parse(await readFile(new URL(`../src/modules/Tools/reference/git-${language}.json`, import.meta.url), "utf8"))
    for (const token of markdown.parse(memo.markdown, {})) {
      if (token.type !== "fence") continue
      const code = token.content.replace(/\n$/, "")
      blocks[code] = code.split("\n").flatMap((line, index) => {
        const tokens = line.trim().startsWith("#")
          ? [{ text: line, color: "#64748B", italic: true }]
          : highlighter.codeToTokens(line, { lang: "bash", theme: "github-dark" }).tokens[0]
            .map(({ content, color }) => ({ text: content, color: color ?? "#E1E4E8" }))
        return index === 0 ? tokens : [{ text: "\n", color: "#E1E4E8" }, ...tokens]
      })
    }
  }
} finally {
  highlighter.dispose()
}
await writeFile(new URL("../src/modules/Tools/reference/git-highlights.json", import.meta.url),
  "{\n" + Object.entries(blocks).map(([code, spans]) => `  ${JSON.stringify(code)}: ${JSON.stringify(spans)}`).join(",\n") + "\n}\n")
