import { Canvas, computed, token } from "nsh"

// Each preview row has room for 64 fixed-width glyphs in the 80 pt rail.
const columns = 64
const rowHeight = 2

export function LogOverview(p: {
  lines: string[]
  first: number
  last: number
  jump(line: number): void
}) {
  const starts = computed(() => {
    const offsets = new Uint32Array(p.lines.length + 1)
    for (let i = 0; i < p.lines.length; i++)
      offsets[i + 1] = offsets[i] + Math.max(1, Math.ceil(p.lines[i].length / columns))
    return offsets
  })
  let stride = 1
  const lineAt = (previewRow: number) => {
    const offsets = starts()
    let low = 0, high = offsets.length - 1
    while (low + 1 < high) {
      const mid = Math.floor((low + high) / 2)
      if (offsets[mid] <= previewRow) low = mid
      else high = mid
    }
    return low
  }
  return (
    <Canvas
      testID="log-overview"
      accessible={false}
      class="w-20 shrink-0 bg-editor"
      onPress={({ position }) => p.jump(lineAt(Math.floor(position.y / rowHeight) * stride))}
      draw={(ctx, size) => {
        const offsets = starts()
        const total = offsets[offsets.length - 1]
        const capacity = Math.max(1, Math.floor(size.height / rowHeight))
        stride = Math.max(1, Math.ceil(total / capacity))
        const first = Math.min(p.first, p.lines.length - 1)
        const last = Math.min(p.last + 1, p.lines.length)
        const top = Math.floor(offsets[first] / stride) * rowHeight
        ctx.fillStyle = token("log-text")
        ctx.globalAlpha = 0.12
        ctx.fillRect(0, top, size.width, Math.ceil(offsets[last] / stride) * rowHeight - top)
        ctx.font = "2px monospace"
        ctx.textBaseline = "top"
        ctx.fillStyle = token("log-text")
        ctx.globalAlpha = 0.55
        for (let row = 0; row < total; row += stride) {
          const line = lineAt(row)
          const start = (row - offsets[line]) * columns
          ctx.fillText(p.lines[line].slice(start, start + columns), 0, row / stride * rowHeight)
        }
      }}
    />
  )
}
