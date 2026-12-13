// Matches the PHP common drawer. Work on spans so one edit never serializes
// unrelated ini sections or changes the file's line endings.
export const defaults = (ca: string) => ({
  log_errors: "On", error_log: "", display_errors: "On", short_open_tag: "On", file_uploads: "On",
  "cgi.fix_pathinfo": "1", max_execution_time: "300", max_input_time: "60", memory_limit: "128M",
  post_max_size: "20M", upload_max_filesize: "20M", max_file_uploads: "20", default_socket_timeout: "60",
  error_reporting: "E_ALL & ~E_NOTICE", "date.timezone": "PRC", "curl.cainfo": ca, "openssl.cafile": ca,
})
export type Key = keyof ReturnType<typeof defaults>
export const names = Object.keys(defaults("")) as Key[]
export const files = new Set<Key>(["error_log", "curl.cainfo", "openssl.cafile"])
const sections: Partial<Record<Key, string>> = {
  "cgi.fix_pathinfo": "PHP-CGI", "curl.cainfo": "curl", "openssl.cafile": "openssl",
}
const sectionFor = (key: Key) => sections[key] ?? "PHP"

type Line = {
  value: string
  complex: boolean
  from: number
  to: number
  line: number
  end: number
  quote: string
  section: string
}

export function inspect(text: string) {
  const entries = new Map<Key, Line>()
  const all = new Map<Key, Line[]>()
  const headers = new Map<string, number>()
  let section = ""
  for (const match of text.matchAll(/[^\n]+(?:\n|$)/g)) {
    const line = match.index
    const end = line + match[0].length
    const content = match[0].replace(/\r?\n$/, "")
    const header = content.match(/^\s*\[([^\]]+)\]/)
    if (header) {
      section = header[1].trim()
      headers.set(section, end)
      continue
    }
    // Per-host and per-directory values are not global settings.
    if (/^(?:PATH|HOST)\s*=/i.test(section)) continue
    const field = content.match(/^(\s*([\w.]+)\s*=\s*)(.*)$/)
    const key = field?.[2] as Key
    if (!field || !names.includes(key)) continue
    if (section && section !== "PHP" && section !== sectionFor(key) &&
        !(key === "date.timezone" && section === "Date")) continue
    const raw = field[3]
    const quoted = raw.match(/^("([^"]*)"|'([^']*)')\s*(?:;.*)?$/)
    const complex = !quoted && /^["']/.test(raw)
    const value = quoted ? quoted[2] ?? quoted[3] : raw.split(";")[0].trimEnd()
    const from = line + field[1].length
    const to = from + (quoted ? quoted[1].length : value.length)
    const entry = { value, complex, from, to, line, end, quote: quoted ? raw[0] : "", section }
    const rows = all.get(key) ?? []
    rows.push(entry)
    all.set(key, rows)
    const prior = entries.get(key)
    if (!prior || section === sectionFor(key) ||
        (prior.section !== sectionFor(key) && (!section || prior.section !== ""))) entries.set(key, entry)
  }
  return { entries, all, headers }
}

export function edit(text: string, key: Key, value: string | null) {
  const { entries, all, headers } = inspect(text)
  const row = entries.get(key)
  if (row?.complex) return text
  if (value === null) {
    const rows = all.get(key) ?? []
    if (rows.some(line => line.complex)) return text
    for (const item of rows.reverse()) {
      const comment = text.slice(item.to, item.end).indexOf(";")
      const resume = comment < 0 ? item.end : item.to + comment
      text = text.slice(0, item.line) + text.slice(resume)
    }
    return text
  }
  const quote = files.has(key) ? '"' : row?.quote ?? ""
  if (/[\r\n\0]/.test(value) || (quote ? value.includes(quote) : /[;"']/.test(value))) return text
  const literal = quote + value.trim() + quote
  if (row) {
    const pad = row.from === row.to && text[row.from - 1] === "=" ? " " : ""
    const gap = text[row.to] === ";" ? " " : ""
    return text.slice(0, row.from) + pad + literal + gap + text.slice(row.to)
  }
  const section = sectionFor(key)
  const newline = text.includes("\r\n") ? "\r\n" : "\n"
  const header = headers.get(section)
  const position = header ?? text.length
  const before = text.slice(0, position)
  return before + (before && !before.endsWith("\n") ? newline : "") +
    (header === undefined ? "[" + section + "]" + newline : "") +
    key + " = " + literal + newline + text.slice(position)
}
