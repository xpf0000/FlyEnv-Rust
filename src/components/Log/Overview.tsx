import { Canvas, computed, token } from "nsh"

/** Render a bounded sample of the actual buffer, mapping each preview row to a logical line. */
export function LogOverview(p: {
  text: string
  first: number
  last: number
  jump(line: number): void
}) {
  const lines = computed(() => p.text.split("\n"))
  let stride = 1
  return (
    <Canvas
      testID="log-overview"
      accessible={false}
      class="w-20 shrink-0 bg-editor"
      onPress={({ position }) => {
        const line = Math.floor(position.y / 2) * stride
        p.jump(Math.max(0, Math.min(line, lines().length - 1)))
      }}
      draw={(ctx, size) => {
        const rows = lines()
        const capacity = Math.max(1, Math.floor(size.height / 2))
        stride = Math.max(1, Math.ceil(rows.length / capacity))
        const start = Math.floor(p.first / stride) * 2
        const stop = (Math.floor(p.last / stride) + 1) * 2
        ctx.fillStyle = token("accent")
        ctx.fillRect(0, start, size.width, Math.min(size.height, stop) - start)
        ctx.font = "2px monospace"
        ctx.textBaseline = "top"
        const color = token("muted-foreground")
        const error = token("destructive")
        const warn = token("warning")
        for (let i = 0; i < rows.length; i += stride) {
          const snippet = rows[i].slice(0, 96)
          ctx.fillStyle = /\[(?:error|emerg|crit)\]/i.test(snippet)
            ? error
            : /\[warn\]/i.test(snippet)
              ? warn
              : color
          ctx.fillText(snippet, 0, (i / stride) * 2)
        }
      }}
    />
  )
}
