import type { LanguageProject } from "./Wire"

type StoredPorts = Pick<LanguageProject, "projectPort" | "additionalProjectPorts">
const valid = (port: number) => Number.isInteger(port) && port > 0 && port <= 65535

export function projectPort(input: string) {
  const value = Number(input)
  return /^[0-9]+$/.test(input.trim()) && valid(value) ? value : undefined
}

export function inspectPorts(item: StoredPorts) {
  const primary = valid(item.projectPort) ? item.projectPort : undefined
  const seen = new Set([primary])
  const stored = item.additionalProjectPorts
  if (stored === undefined) return { primary, extra: [], invalid: !primary }
  if (!Array.isArray(stored)) return { primary, extra: [], invalid: true }
  const extra = stored.filter((port) => {
    if (!valid(port) || seen.has(port)) return false
    seen.add(port)
    return true
  })
  return { primary, extra, invalid: !primary || extra.length !== stored.length }
}

// A popover may still hold an action for a port removed by a newer snapshot.
export function projectUrl(item: StoredPorts, port: number, additional: boolean) {
  const current = inspectPorts(item)
  if (!valid(port) || !(additional ? current.extra.includes(port) : current.primary === port)) return
  return "http://127.0.0.1:" + port
}
