import type { EditorTheme } from "../../bridge"
import type { EditorDecoration, EditorRange } from "nsh/base"

// Monaco's INI tokenizer and its bracket pair colors, in NSH's UTF-16 coordinates.
// Only visible logical rows produce decorations. Text, selection and wrapping stay native.
const bracketColors = ["text-log-bracket", "text-log-bracket-2", "text-log-bracket-3"]
const opening: Record<string, string> = { "[": "]", "(": ")", "{": "}" }

// visibleIni splits the text once per revision. Store only the unmatched
// bracket stack at line boundaries, shared by adjacent rows, never the text
// or the potentially large arrays of editor decorations.
type Bracket = { close: string; depth: number; parent?: Bracket }
const starts = new WeakMap<string[], (Bracket | undefined)[]>()

export function logDecorations(lines: string[], range: EditorRange,
  mode: "log" | "config" | "document" | "monaco" = "log", theme?: EditorTheme): EditorDecoration[] {
  const decorations: EditorDecoration[] = []
  const cache = mode === "monaco" ? (starts.get(lines) ?? [undefined]) : undefined
  if (cache) starts.set(lines, cache)
  const from = cache ? Math.min(range.start.line, cache.length - 1) : range.start.line
  let stack = cache?.[from]
  const contrast = mode === "monaco" && theme === "hc-black"
  const document = mode === "document" || mode === "monaco"
  const bracket = (depth: number) => contrast && depth % 3 === 2
    ? "text-log-hc-bracket" : bracketColors[depth % 3]
  for (let line = from; line <= range.end.line && line < lines.length; line++) {
    if (!document) stack = undefined
    const source = lines[line]
    if (cache) {
      cache[line + 1] = stack
      // The original editor skips tokenization at this limit without
      // losing the outgoing state of the last line it did tokenize.
      if (source.length >= 20000) continue
      if (line < range.start.line && !/[()[\]{}]/.test(source)) continue
    }
    const first = line === range.start.line ? range.start.column : 0
    const end = line === range.end.line ? range.end.column : source.length
    const add = (start: number, stop: number, color: string) => {
      if (line < range.start.line || stop <= first || start >= end || (cache && stop <= start)) return
      decorations.push({
        range: { start: { line, column: start }, end: { line, column: stop } },
        class: color,
      })
    }
    // Monaco's INI lexer consumes indentation before its anchored comment
    // rule. An indented # marker in a server block retains the text color.
    if (document ? /^[#;]/.test(source) : /^\s*[#;]/.test(source)) {
      add(0, source.length, "text-log-comment")
      continue
    }
    const section = /^\[[^\]]*\]/.exec(source)?.[0]
    // Monarch rechecks its key rule after advancing over punctuation.
    // In "api-port = 8108" it highlights only "port". Ignore quoted values.
    const key = mode === "monaco" ? undefined : /^\w+(?=\s*=)/.exec(source)?.[0]
    if (section) add(1, section.length - 1, contrast ? "text-log-keyword" : "text-log-section")
    if (key) add(0, key.length, "text-log-key")
    const tokens = mode === "monaco"
      ? /\b(\w+)(?=\s*=)|\d+|"(?:\\.|[^"\\])*(?:"|$)|'(?:\\.|[^'\\])*(?:'|$)|[()[\]{}]/g
      : /\d+|"(?:\\.|[^"\\])*(?:"|$)|'(?:\\.|[^'\\])*(?:'|$)|[()[\]{}]/g
    for (const match of source.matchAll(tokens)) {
      const start = match.index
      if (!cache && start >= end) break
      const word = match[0]
      const stop = start + word.length
      if (word.length === 1 && opening[word]) {
        const depth = stack?.depth ?? 0
        add(start, stop, bracket(depth))
        stack = { close: opening[word], depth: depth + 1, parent: stack }
      } else if (word === "]" || word === ")" || word === "}") {
        if (stack?.close === word) {
          stack = stack.parent
          add(start, stop, bracket(stack?.depth ?? 0))
        } else {
          // A configuration block can start above the viewport.
          add(start, stop, mode === "log" ? "text-log-unmatched" : bracketColors[0])
        }
      } else if (start >= (section?.length ?? key?.length ?? 0)) {
        if (match[1]) {
          add(start, stop, "text-log-key")
          const delimiter = source.indexOf("=", stop)
          add(delimiter, delimiter + 1, contrast ? "text-log-hc-delimiter" : "text-log-delimiter")
        } else add(start, stop, /^\d/.test(word) ? "text-log-number" : "text-log-string")
      }
    }
    if (cache) cache[line + 1] = stack
  }
  return decorations
}
