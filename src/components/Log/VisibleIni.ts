import { cleanup, computed, signal } from "nsh"
import type { EditorRange, EditorRef } from "nsh/base"
import { logDecorations } from "./Ini"

// The original shared configuration, hosts and log readers use Monaco INI.
// Keep NSH's editing commands, but color visible rows in the editor's theme.
export function visibleIni(value: () => string, ref: () => EditorRef | undefined,
  decorate: (lines: string[], range: EditorRange) => ReturnType<typeof logDecorations> = logDecorations) {
  const lines = computed(() => value().split("\n"))
  const visible = signal<EditorRange>({ start: { line: 0, column: 0 }, end: { line: 0, column: 0 } })
  const colors = computed(() => decorate(lines(), visible()))
  let generation = 0
  let mounted = true
  cleanup(() => { mounted = false })
  const update = async () => {
    const current = ++generation
    const editor = ref()
    const range = await editor?.visibleRange()
    if (!mounted || current !== generation || !range || ref() !== editor) return
    const old = visible()
    if (range.start.line !== old.start.line || range.start.column !== old.start.column ||
        range.end.line !== old.end.line || range.end.column !== old.end.column)
      visible.set(range)
  }
  return { lines, visible, colors, update }
}
