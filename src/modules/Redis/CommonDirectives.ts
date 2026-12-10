// Redis accepts one directive per line. Track source offsets to preserve comments,
// leading whitespace and unrelated options when a card changes.
export const defaults = {
  port: "6379", timeout: "0", maxclients: "10000", databases: "16", requirepass: "", maxmemory: "0",
}
export type Directive = keyof typeof defaults
export const names = Object.keys(defaults) as Directive[]

interface Line {
  start: number
  end: number
  valueStart: number
  valueEnd: number
  value: string
  complex: boolean
}

function readValue(raw: string): string | undefined {
  if (raw.startsWith('"')) {
    if (!/^"(?:[^"\\]|\\.)*"$/.test(raw)) return
    // Keep edits to printable, losslessly representable Redis strings.
    if (/\\(?!["\\])/.test(raw.replace(/\\\\/g, ""))) return
    return raw.slice(1, -1).replace(/\\(["\\])/g, "$1")
  }
  if (raw.startsWith("'")) {
    if (!/^'(?:[^']|\\')*'$/.test(raw)) return
    return raw.slice(1, -1).replace(/\\'/g, "'")
  }
  if (raw && !/[\s'"]/.test(raw)) return raw
}

export function inspect(text: string) {
  const entries = new Map<Directive, Line>()
  const occurrences = new Map<Directive, Line[]>()
  let start = 0
  for (const line of text.split("\n")) {
    const end = start + line.length
    const match = /^([ \t]*)([\w-]+)([ \t]+)(.*?)([ \t\r]*)$/.exec(line)
    if (match && Object.hasOwn(defaults, match[2].toLowerCase())) {
      const name = match[2].toLowerCase() as Directive
      const value = readValue(match[4])
      const hit = {start, end: Math.min(end + 1, text.length),
        valueStart: start + match[1].length + match[2].length + match[3].length,
        valueEnd: end - match[5].length, value: value ?? "", complex: value === undefined}
      const prior = occurrences.get(name) ?? []
      prior.push(hit)
      occurrences.set(name, prior)
      entries.set(name, hit)
    }
    start = end + 1
  }
  return { entries, occurrences }
}

function fieldValue(name: Directive, value: string): string | undefined {
  if (name === "requirepass") {
    if (/[\u0000-\u001f\u007f]/.test(value)) return
    return JSON.stringify(value)
  }
  if (name === "maxmemory") return /^\d+(?:[kmg]b?)?$/i.test(value) ? value : undefined
  if (!/^\d+$/.test(value)) return
  const number = Number(value)
  if (!Number.isSafeInteger(number) || number > (name === "port" ? 65535 : 2147483647) ||
      ((name === "databases" || name === "maxclients") && !number)) return
  return value
}

export function editDirective(text: string, name: Directive, value: string | null): string {
  const { entries, occurrences } = inspect(text)
  const hit = entries.get(name)
  if (value === null) {
    for (const line of (occurrences.get(name) ?? []).slice().reverse())
      text = text.slice(0, line.start) + text.slice(line.end)
    return text
  }
  const encoded = fieldValue(name, value)
  if (encoded === undefined || hit?.complex || hit?.value === value) return text
  if (hit) return text.slice(0, hit.valueStart) + encoded + text.slice(hit.valueEnd)
  const eol = text.includes("\r\n") ? "\r\n" : "\n"
  return text + (text && !text.endsWith("\n") ? eol : "") + name + " " + encoded + eol
}
