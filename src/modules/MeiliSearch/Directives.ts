import { fields } from "./Fields"

interface Entry {
  value: string
  complex: boolean
  row: number
  suffix: string
}

// Only change the top-level scalar selected by this card. TOML comments,
// literal strings and '=' inside values must survive a round trip.
const assignment = /^\s*(#\s*)?(?:"(\w+)"|'(\w+)'|(\w+))\s*=\s*(.*)$/
const scalar = /^("(?:[^"\\]|\\.)*"|'[^']*'|true|false|[0-9]+)(\s*(?:#.*)?)$/

function parse(raw: string, row: number): Entry {
  const matched = scalar.exec(raw)
  if (matched) {
    const token = matched[1]!
    try {
      const value = token.startsWith('"') ? JSON.parse(token) as string
        : token.startsWith("'") ? token.slice(1, -1) : token
      return { value, complex: false, row, suffix: matched[2] ?? "" }
    } catch { /* Leave uncommon TOML escapes to the source editor. */ }
  }
  return { value: raw, complex: true, row, suffix: "" }
}

export function inspect(text: string) {
  const entries = new Map<string, Entry>()
  const commented = new Map<string, Entry>()
  const lines = text.split(/\r?\n/)
  let insertion = 0
  for (let row = 0; row < lines.length; row++) {
    const line = lines[row]!
    if (/^\s*\[/.test(line)) break
    if (!/^\s*#/.test(line) && /(?:"""|''')/.test(line)) {
      insertion = -1
      break
    }
    const match = assignment.exec(line)
    if (!match) continue
    const name = match[2] ?? match[3] ?? match[4]!
    if (!Object.hasOwn(fields, name)) continue
    const entry = parse(match[5]!, row)
    if (match[1]) {
      if (!entry.complex && !commented.has(name)) commented.set(name, entry)
    } else {
      if (entries.has(name)) entry.complex = true
      entries.set(name, entry)
    }
  }
  return { lines, entries, commented, insertion }
}

export function edit(text: string, name: string, value: string | null) {
  if (!Object.hasOwn(fields, name)) return text
  const { lines, entries, commented, insertion } = inspect(text)
  const row = entries.get(name)
  if (insertion < 0 || row?.complex || value === row?.value) return text
  if (value === null) {
    if (!row) return text
    if (row.suffix.trim()) lines[row.row] = row.suffix.trimStart()
    else lines.splice(row.row, 1)
  } else {
    const field = fields[name]!
    if (field.options && !field.options.includes(value)) return text
    if (!field.options && !field.quoted && !/^[1-9][0-9]*$/.test(value)) return text
    const literal = field.quoted ? JSON.stringify(value) : value
    const updated = name + " = " + literal
    const position = row ?? commented.get(name)
    if (position) lines[position.row] = updated + position.suffix
    else lines.unshift(updated)
  }
  return lines.join("\n")
}
