import type { EditorDecoration, EditorRange } from "nsh/base"

// Monaco's INI tokenizer and its bracket pair colors, in NSH's UTF-16 coordinates.
// Only visible logical rows produce decorations. Text, selection and wrapping stay native.
const bracketColors = ["text-log-bracket", "text-log-bracket-2", "text-log-bracket-3"]
const opening: Record<string, string> = { "[": "]", "(": ")", "{": "}" }

export function logDecorations(lines: string[], range: EditorRange,
  mode: "log" | "config" | "document" = "log"): EditorDecoration[] {
  const decorations: EditorDecoration[] = []
  const stack: string[] = []
  for (let line = range.start.line; line <= range.end.line && line < lines.length; line++) {
    if (mode !== "document") stack.length = 0
    const source = lines[line]
    const first = line === range.start.line ? range.start.column : 0
    const end = line === range.end.line ? range.end.column : source.length
    const add = (start: number, stop: number, color: string) => {
      if (stop <= first || start >= end) return
      decorations.push({
        range: { start: { line, column: start }, end: { line, column: stop } },
        class: color,
      })
    }
    // Monaco's INI lexer consumes indentation before its anchored comment
    // rule. An indented # marker in a server block retains the text color.
    if (mode === "document" ? /^[#;]/.test(source) : /^\s*[#;]/.test(source)) {
      add(0, source.length, "text-log-comment")
      continue
    }
    const section = /^\[[^\]]*\]/.exec(source)?.[0]
    const key = /^\w+(?=\s*=)/.exec(source)?.[0]
    if (section) add(1, section.length - 1, "text-log-section")
    if (key) add(0, key.length, "text-log-key")
    const tokens = /\d+|"(?:\\.|[^"\\])*(?:"|$)|'(?:\\.|[^'\\])*(?:'|$)|[()[\]{}]/g
    for (const match of source.matchAll(tokens)) {
      const start = match.index
      if (start >= end) break
      const word = match[0]
      const stop = start + word.length
      if (opening[word]) {
        add(start, stop, bracketColors[stack.length % bracketColors.length])
        stack.push(opening[word])
      } else if (word === "]" || word === ")" || word === "}") {
        if (stack.at(-1) === word) {
          stack.pop()
          add(start, stop, bracketColors[stack.length % bracketColors.length])
        } else {
          // A configuration block can start above the viewport.
          add(start, stop, mode === "log" ? "text-log-unmatched" : bracketColors[0])
        }
      } else if (start >= (section?.length ?? key?.length ?? 0)) {
        add(start, stop, /^\d/.test(word) ? "text-log-number" : "text-log-string")
      }
    }
  }
  return decorations
}
