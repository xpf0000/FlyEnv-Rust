export const defaults = {
  Timeout: "60", KeepAlive: "Off", KeepAliveTimeout: "15", MaxKeepAliveRequests: "1000", LimitRequestBody: "0",
}
type Name = keyof typeof defaults
export const names = Object.keys(defaults) as Name[]

function valid(name: Name, value: string) {
  if (name === "KeepAlive") return /^(on|off)$/i.test(value)
  return /^\d+$/.test(value) && Number(value) <= 2147483647
}

export function inspect(text: string) {
  const entries = new Map<Name, {value: string; complex: boolean; start: number; end: number; offset: number}>()
  let start = 0
  for (const line of text.split("\n")) {
    const match = /^([ \t]*([a-z]+)[ \t]+)(.*?)[ \t\r]*$/i.exec(line)
    const name = match && names.find(key => key.toLowerCase() === match[2].toLowerCase())
    if (name) {
      const raw = match[3]
      const value = name === "KeepAlive" && valid(name, raw) ? (/^on$/i.test(raw) ? "On" : "Off") : raw
      entries.set(name, {value, complex: entries.has(name) || !valid(name, raw), start,
        end: start + line.length + 1, offset: start + match[1].length})
    }
    start += line.length + 1
  }
  return { entries }
}

export function edit(text: string, name: Name, value: string | null) {
  const hit = inspect(text).entries.get(name)
  if (hit?.complex || hit?.value === value) return text
  if (value === null) return hit ? text.slice(0, hit.start) + text.slice(hit.end) : text
  if (!valid(name, value)) return text
  if (hit) return text.slice(0, hit.offset) + value + text.slice(hit.offset + hit.value.length)
  return name + " " + value + (text.includes("\r\n") ? "\r\n" : "\n") + text
}

const managed = "\n# FlyEnv managed server settings (read-only)\n"

// A legacy main/default file may point to arbitrary modules, logs and vhosts.
// Merge only root-level Common values. A normal private file is imported verbatim.
export function legacySettings(source: string, draft: string) {
  const parts = source.split(managed)
  const current = draft.split(managed)
  if (parts.length > 2 || current.length > 2) return false
  if (parts.length === 2 && parts[1] === current[1]) return null
  if (!/^[ \t]*(?:ServerRoot|LoadModule|PidFile|IncludeOptional|Define[ \t]+SRVROOT)\s/im.test(source)) return null
  const blocks: string[] = []
  const fields = new Map<Name, string>()
  for (const raw of source.split(/\r\n?|\n/)) {
    const line = raw.trim()
    if (!line || line.startsWith("#")) continue
    if (line.endsWith("\\")) return false
    if (line.startsWith("<")) {
      const tag = /^<(\/?)([a-z]+)(?:\s+[^<>]+)?>$/i.exec(line)
      if (!tag) return false
      const name = tag[2].toLowerCase()
      if (!tag[1]) blocks.push(name)
      else if (blocks.pop() !== name || line.toLowerCase() !== "</" + name + ">") return false
      continue
    }
    if (blocks.length) continue
    const [key, value, extra] = line.split(/\s+/)
    const name = names.find(field => field.toLowerCase() === key.toLowerCase())
    if (!name) continue
    if (fields.has(name) || extra !== undefined || !value || !valid(name, value)) return false
    fields.set(name, value)
  }
  if (blocks.length || !fields.size || /^[ \t]*</m.test(current[0])) return false
  const { entries } = inspect(draft)
  let text = draft
  for (const [key, value] of fields) {
    if (entries.get(key)?.complex) return false
    text = edit(text, key, value)
  }
  return {text, summary: Array.from(fields, ([name, value]) => name + " " + value).join("\n")}
}
