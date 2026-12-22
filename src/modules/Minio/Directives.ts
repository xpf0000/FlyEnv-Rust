import { fields } from "./Fields"

// Match the service parser. Only the first '=' separates key and value.
function assignment(line: string) {
  const match = /^(MINIO_\w+)\s*=(.*)$/.exec(line.trim())
  if (!match || !Object.hasOwn(fields, match[1])) return
  const raw = match[2].trim()
  return { key: match[1], value: raw.replace(/^(["'])(.*)\1$/, "$2") }
}

export function inspect(text: string) {
  const entries = new Map<string, { value: string; complex: boolean }>()
  for (const line of text.split(/\r?\n/)) {
    const item = assignment(line)
    if (item) entries.set(item.key, { value: item.value, complex: false })
  }
  return { entries }
}

export function edit(text: string, name: string, value: string | null) {
  if (!Object.hasOwn(fields, name) || (value !== null && /[\x00-\x1f\x7f]/.test(value))) return text
  const lines = text.split(/(?<=\n)/)
  const matches = (line: string) => assignment(line)?.key === name
  // Removing only the last assignment would reactivate its predecessor.
  if (value === null) return lines.filter(line => !matches(line)).join("")
  const index = lines.map(matches).lastIndexOf(true)
  if (index >= 0 && assignment(lines[index])?.value === value) return text
  const marker = (name === "MINIO_ROOT_USER" || name === "MINIO_ROOT_PASSWORD") && value === "<stored-credential>"
  const next = name + "=" + (fields[name].quoted && !marker ? '"' + value + '"' : value)
  if (index < 0) return next + (text.includes("\r\n") ? "\r\n" : "\n") + text
  lines[index] = next + (lines[index].match(/\r?\n$/)?.[0] ?? "")
  return lines.join("")
}
