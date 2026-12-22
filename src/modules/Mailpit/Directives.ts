import { defaults } from "./Fields"

function assignment(line: string) {
  return /^\s*(MP_\w+)=(.*)$/.exec(line.trim())
}

export function inspect(text: string) {
  const entries = new Map<string, { value: string; complex: boolean }>()
  for (const line of text.split(/\r?\n/)) {
    const match = assignment(line)
    if (match && Object.hasOwn(defaults, match[1]))
      entries.set(match[1], { value: match[2], complex: false })
  }
  return { entries }
}

// Update the last effective assignment. Disable all duplicates together so
// that an older value cannot silently become active after saving.
export function edit(text: string, name: string, value: string | null) {
  if (!Object.hasOwn(defaults, name) || (value !== null && /[\r\n\0]/.test(value))) return text
  const newline = text.includes("\r\n") ? "\r\n" : "\n"
  const lines = text.split(/(?<=\n)/)
  const matches = (line: string) => assignment(line)?.[1] === name
  if (value === null) return lines.filter(line => !matches(line)).join("")
  const index = lines.map(matches).lastIndexOf(true)
  const next = name + "=" + value
  if (index < 0) return next + newline + text
  lines[index] = next + (lines[index].match(/\r?\n$/)?.[0] ?? "")
  return lines.join("")
}
