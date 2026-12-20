import { signal } from "nsh"
import { RandExp } from "./randexp"
import { diagram } from "./Diagram"

type Capture = { name: string; value: string; start: number; end: number }
export type Match = { index: number; value: string; captures: Capture[]; groups: Capture[] }

export function matches(pattern: string, text: string, flags: string): Match[] {
  const rows: Match[] = []
  try {
    const regex = new RegExp(pattern, "d" + flags.replace("uv", "u"))
    for (;;) {
      const match = regex.exec(text)
      if (!match?.[0]) break
      const captures: Capture[] = [], groups: Capture[] = []
      for (let i = 1; i < match.length; i++) {
        // The original discards the entire result if a capture didn't participate.
        const range = match.indices?.[i]
        if (!range) return []
        captures.push({ name: String(i), value: match[i], start: range[0], end: range[1] })
      }
      for (const [name, value] of Object.entries(match.groups ?? {})) {
        const range = match.indices?.groups?.[name]
        if (!range) return []
        groups.push({ name, value, start: range[0], end: range[1] })
      }
      rows.push({ index: match.index, value: match[0], captures, groups })
      if (!regex.global) break
    }
    return rows
  } catch {
    return []
  }
}

// Bound generated work even for nested repetitions, independently of matching.
class Sample extends RandExp {
  private remaining = 65536
  override _gen(node: Parameters<RandExp["_gen"]>[0], groups: string[]): string {
    if (--this.remaining < 0) throw Error("Sample too large")
    const result = super._gen(node, groups)
    if (result.length > 65536) throw Error("Sample too large")
    return result
  }
}

export function createStore() {
  const pattern = signal(""), text = signal(""), flags = signal("gsu")
  const error = signal(""), sample = signal(""), rows = signal<Match[]>([])
  const graph = signal(diagram(""))
  const update = () => rows.set(matches(pattern(), text(), flags()))
  function edit(value: string) {
    if (pattern() === value) return
    pattern.set(value)
    update()
    try {
      new RegExp(value)
      error.set("")
    } catch (e) {
      error.set("Invalid regex: " + String(e))
    }
    try {
      sample.set(new Sample(new RegExp(value.replace(/\(\?<[^>]*>/g, "(?:"))).gen())
    } catch {
      sample.set("")
    }
    graph.set(diagram(value))
  }
  function toggle(key: string) {
    flags.set([..."gimsuv"].filter(k => k === key ? !flags().includes(k) : flags().includes(k)).join(""))
    update()
  }
  return { pattern, text, flags, error, sample, rows, graph, edit, toggle,
    input(value: string) { text.set(value); update() } }
}
