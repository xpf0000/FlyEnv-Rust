import type { EditorDecoration, EditorRange } from "nsh/base"
import type { EditorTheme } from "../../bridge"
import { logDecorations } from "../Log/Ini"

export function configSyntax(language: string | undefined, editor: EditorTheme, scheme: "dark" | "light") {
  if (!language || ["ini", "conf", "nginx"].includes(language)) return "ini"
  const dark = editor === "auto" ? scheme === "dark" : editor === "vs-dark" || editor === "hc-black"
  return dark === (scheme === "dark") ? "native" : language
}

// NSH 0.8.1's built-in token palette follows the application. In an opposing
// scheme use editor colors for the configuration formats the modules supply.
export function configColors(lines: string[], range: EditorRange, mode: string): EditorDecoration[] {
  if (mode === "native") return []
  if (mode === "ini") return logDecorations(lines, range, "config")
  const marks: EditorDecoration[] = []
  const xml = mode === "xml"
  const tokens = xml
    ? /<!--.*?(?:-->|$)|<\/?[\w:.-]+|(?<![\w:.-])[\w:.-]+(?=\s*=)|"[^"]*"|'[^']*'/g
    : /#.*$|"(?:\\.|[^"\\])*"|'[^']*'|(?<![\w.-])[\w.-]+(?=\s*[:=])|\b(?:true|false|null|\d+(?:\.\d+)?)\b/g
  for (let line = range.start.line; line <= range.end.line && line < lines.length; line++) {
    for (const match of lines[line].matchAll(tokens)) {
      const start = match.index
      const word = match[0]
      const end = start + word.length
      if (line === range.end.line && start >= range.end.column) break
      if (line === range.start.line && end <= range.start.column) continue
      const color = word.startsWith("<!--") || word.startsWith("#") ? "text-log-comment"
        : word.startsWith("<") ? "text-log-section"
        : /^["']/.test(word) ? "text-log-string"
        : /^(?:true|false|null|\d)/.test(word) ? "text-log-number" : "text-log-key"
      marks.push({ range: { start: { line, column: start }, end: { line, column: end } }, class: color })
    }
  }
  return marks
}
