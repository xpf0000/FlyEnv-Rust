import type { EditorDecoration, EditorRange } from "nsh/base"
import type { EditorTheme } from "../../bridge"

// Match the YAML tokens used by the OpenSearch editor. This only paints
// visible text. Configuration parsing, validation and saving stay in Rust.
const keywords = new Set(["true", "True", "TRUE", "false", "False", "FALSE", "null", "Null", "~"])
const number = /^(?:[+-]?\d+(?:\.\d+)?(?:e[+-][1-9]\d*)?|0o[0-7]+|[+-]?\.(?:inf|Inf|INF)|\.(?:nan|Nan|NAN)|\d{4}-\d\d-\d\d(?:[Tt ]\d\d:\d\d:\d\d(?:\.\d+)?(?: ?[+-]\d\d?(?::\d\d)?|Z)?)?)$/
const brackets = ["text-log-bracket", "text-log-bracket-2", "text-log-bracket-3"]
const rootKey = /(?:(?:".*?"|'.*?')[ \t]*|[^#'"]*?)(?=:(?: |$))/y
const objectKey = /(?:".*?"|'.*?'|[^,{\[]+?)(?=: )/y

type Flow = { close: string; depth: number; parent?: Flow }
// A scalar stores its indentation (-1 until the first indented line).
// Flow collections share the same stack until a bracket opens or closes.
type State = Flow | number | undefined
const starts = new WeakMap<string[], State[]>()

export function yamlColors(lines: string[], range: EditorRange, theme: EditorTheme): EditorDecoration[] {
  const marks: EditorDecoration[] = []
  const string = theme === "hc-light" ? "text-log-string" : "text-log-yaml-string"
  const highContrast = theme === "hc-black"
  const bracket = (depth: number) => highContrast && depth % 3 === 2
    ? "text-log-hc-bracket" : brackets[depth % 3]
  // visibleIni supplies a fresh array on every edit. Only the first visit
  // to a distant row needs to reconstruct context above the visible area.
  const cache = starts.get(lines) ?? [undefined]
  starts.set(lines, cache)
  const from = Math.min(range.start.line, cache.length - 1)
  rows: for (let line = from; line <= range.end.line && line < lines.length; line++) {
    const text = lines[line]
    const state = cache[line]
    cache[line + 1] = state
    if (text.length >= 20000) continue
    const add = (start: number, end: number, color: string) => {
      if (line < range.start.line || start >= end || (line === range.start.line && end <= range.start.column) ||
          (line === range.end.line && start >= range.end.column)) return
      marks.push({ range: { start: { line, column: start }, end: { line, column: end } }, class: color })
    }
    let i = text.search(/\S/)
    if (i < 0 || (state === -1 && i === 0)) continue
    if (typeof state === "number" && i > 0 && (state === -1 || i === state)) {
      cache[line + 1] = i
      add(0, text.length, string)
      continue
    }
    let flow: Flow | undefined = typeof state === "object" ? state : undefined
    while (i < text.length) {
      const start = i
      const c = text[i]
      if (/\s/.test(c)) { i++; continue }
      if (c === "#") { add(i, text.length, "text-log-comment"); break }
      if (!flow) {
        if (c === "%" && text[i + 1] && text[i + 1] !== " ") {
          if (highContrast) add(i, text.length, "text-log-hc-directive")
          break
        }
        if (text.startsWith("---", i) || text.startsWith("...", i)) { i += 3; continue }
        if ("-?:".includes(c) && text[i + 1] === " ") { i++; continue }
        if ((c === "|" || c === ">") && /^[>|]\d*[+-]?$/.test(text.slice(i))) {
          cache[line + 1] = -1
          continue rows
        }
      } else {
        if (c === flow.close) {
          flow = flow.parent
          add(i, i + 1, bracket(flow?.depth ?? 0))
          i++
          continue
        }
        if (c === ",") {
          add(i, i + 1, highContrast ? "text-log-hc-delimiter" : "text-log-delimiter")
          i++
          continue
        }
        if (flow.close === "}" && c === ":" && text[i + 1] === " ") { i++; continue }
      }
      if (c === "[" || c === "{") {
        const depth: number = flow?.depth ?? 0
        add(i, i + 1, bracket(depth))
        flow = { close: c === "[" ? "]" : "}", depth: depth + 1, parent: flow }
        i++
        continue
      }
      if (c === "!" || ((c === "&" || c === "*") && text[i + 1] && text[i + 1] !== " ")) {
        while (i < text.length && text[i] !== " ") i++
        if (c === "!") add(start, i, "text-log-yaml-tag")
        continue
      }
      // A URL or host:port is a scalar. In a flow mapping the separator
      // requires a space. At the document root it may also end the line.
      const key = !flow ? rootKey : flow.close === "}" ? objectKey : undefined
      if (key) {
        key.lastIndex = i
        const match = key.exec(text)
        if (match) {
          add(start, start + match[0].trimEnd().length, "text-log-yaml-key")
          i = key.lastIndex + 1
          continue
        }
      }
      if (c === '"' || c === "'") {
        i++
        let part = start
        const before = marks.length
        let closed = false
        while (i < text.length) {
          if (text[i] === c) { i++; closed = true; break }
          if (text[i] === "\\" && c === '"' && i + 1 < text.length) {
            add(part, i, string)
            const escape = /^\\(?:[0-7]{1,2}|.)/u.exec(text.slice(i))?.[0] ?? "\\"
            add(i, i + escape.length, "text-log-string")
            i += escape.length
            part = i
          } else i++
        }
        if (closed) add(part, i, string)
        else {
          // An unfinished quote while typing is one invalid string.
          marks.length = before
          add(start, i, "text-log-string")
        }
        continue
      }
      // In plain scalars '#' starts a comment only after whitespace.
      while (i < text.length) {
        if (flow ? text[i] === "," || text[i] === flow.close : text[i] === "#" && /\s/.test(text[i - 1])) break
        i++
      }
      const word = text.slice(start, i)
      const scalar = !flow && i < text.length ? word.trimEnd() : word
      const value = scalar.trimEnd()
      const numeric = flow ? i < text.length : i === text.length
      add(start, start + scalar.length, keywords.has(scalar) ? "text-log-keyword"
        : numeric && number.test(value) ? "text-log-number"
        : numeric && /^0x[\da-fA-F]+$/.test(value) ? highContrast ? "text-log-number" : "text-log-yaml-hex"
        : string)
    }
    cache[line + 1] = flow
  }
  return marks
}
