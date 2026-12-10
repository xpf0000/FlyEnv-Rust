// A card can change one simple directive directly inside the sole top-level http block.
// Keep source offsets so a field edit never regenerates unrelated Nginx configuration.
export const defaults = {
  keepalive_timeout: "60",
  gzip: "off",
  gzip_min_length: "1k",
  gzip_comp_level: "2",
  client_max_body_size: "50m",
  server_names_hash_bucket_size: "128",
  server_names_hash_max_size: "512",
  client_header_buffer_size: "32k",
  client_body_buffer_size: "32k",
}
export type Directive = keyof typeof defaults
export const names = Object.keys(defaults) as Directive[]

interface Occurrence {
  start: number
  end: number
  valueStart: number
  value: string
  complex: boolean
}

export function inspect(text: string) {
  const entries = new Map<Directive, Occurrence>()
  let depth = 0,
    inHttp = false,
    insertion = -1,
    blocks = 0,
    start = -1
  // Consume a whole word, including quoted/escaped parts. Nginx treats # as a
  // comment only between words: an unquoted URL fragment is ordinary text.
  const tokens =
    /#[^\n]*|(?:\\[\s\S]|"(?:\\[\s\S]|[^"\\])*"|'(?:\\[\s\S]|[^'\\])*'|\$\{\w+\}|[^\s"'\\{};$]|\$)+|[{};]|[^\s]/g
  let malformed = false
  for (const match of text.matchAll(tokens)) {
    const token = match[0],
      pos = match.index!
    if (token.startsWith("#")) continue
    if (token === '"' || token === "'" || token === "\\") malformed = true
    if (token !== "{" && token !== "}" && token !== ";") {
      if (start < 0) start = pos
      continue
    }
    const statement = start < 0 ? "" : text.slice(start, pos)
    if (inHttp && depth === 1 && start >= 0) {
      const name = statement.match(/^([\w]+)\b/)?.[1] as Directive
      if (Object.hasOwn(defaults, name)) {
        const parts = statement.match(/^(\w+[ \t]+)([\w. +-]*)$/)
        entries.set(name, {
          start,
          end: pos + 1,
          valueStart: start + (parts?.[1].length ?? 0),
          value: parts?.[2] ?? statement.slice(name.length).trim(),
          complex: entries.has(name) || !parts || token !== ";",
        })
      }
    }
    if (token === "{") {
      if (!depth && statement.trim() === "http") {
        blocks++
        insertion = pos + 1
        inHttp = true
      }
      depth++
    } else if (token === "}") {
      if (--depth < 0 || start >= 0) malformed = true
      if (!depth) inHttp = false
    }
    start = -1
  }
  return { entries, insertion: blocks === 1 && !malformed && !depth && start < 0 ? insertion : -1 }
}

export function editDirective(text: string, name: Directive, value: string | null): string {
  const { entries, insertion } = inspect(text)
  const hit = entries.get(name)
  if (
    insertion < 0 ||
    hit?.complex ||
    (value !== null && (!value.trim() || !/^[\w. +-]+$/.test(value)))
  )
    return text
  if (hit && value !== null) return text.slice(0, hit.valueStart) + value + text.slice(hit.end - 1)
  if (hit) {
    const line = text.lastIndexOf("\n", hit.start - 1) + 1
    const tail = text.slice(hit.end).match(/^[ \t]*\r?\n/)
    if (/^[ \t]*$/.test(text.slice(line, hit.start)) && tail)
      return text.slice(0, line) + text.slice(hit.end + tail[0].length)
    return text.slice(0, hit.start) + text.slice(hit.end)
  }
  if (value === null) return text
  return text.slice(0, insertion) + "\n    " + name + " " + value + ";" + text.slice(insertion)
}
