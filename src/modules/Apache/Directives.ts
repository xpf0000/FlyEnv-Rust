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
