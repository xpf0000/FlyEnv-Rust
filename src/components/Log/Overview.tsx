import { Canvas, computed, PanResponder, signal, View } from "nsh"
import { registerMessages, t } from "../../lang"
import { drawOverviewRows, overviewWidth, previewGutter, previewLineHeight as rowHeight } from "../UI/OverviewCanvas"

registerMessages("logOverview", {
  label: ["Log overview", "日志缩略图"],
  line: ["Line {line} of {total}", "第 {line} 行，共 {total} 行"],
})

export function LogOverview(p: {
  editorWidth: number
  fontSize: number
  lines: string[]
  first: number
  scroll: { top: number; viewport: number; total: number }
  jump(line: number, column: number): void
  scrollTo(top: number): void
}) {
  // The preview uses 2 pt fixed-width glyphs, about 1.25 pt per column.
  const width = computed(() => overviewWidth(p.editorWidth, p.fontSize))
  const columns = computed(() => Math.max(1, Math.floor((width() - previewGutter) / 1.25)))
  const height = signal(0)
  const hover = signal(false)
  const dragging = signal(false)
  let drag: { top: number; scrollPerPoint: number } | undefined

  const starts = computed(() => {
    const count = columns()
    const offsets = new Uint32Array(p.lines.length + 1)
    for (let i = 0; i < p.lines.length; i++)
      offsets[i + 1] = offsets[i] + Math.max(1, Math.ceil(p.lines[i].length / count))
    return offsets
  })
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
  const sampling = computed(() => {
    const offsets = starts()
    const total = offsets[offsets.length - 1]
    const capacity = Math.max(1, Math.floor(height() / rowHeight))
    const stride = Math.max(1, Math.ceil(total / capacity))
    const rows = Math.ceil(total / stride)
    return { rows, stride }
  })
  const metrics = computed(() => {
    const track = sampling().rows * rowHeight
    const maxScroll = Math.max(0, p.scroll.total - p.scroll.viewport)
    // The editor reports physical rows after soft wrapping. Use that extent
    // for dragging, even when one log line fills several screen rows.
    const thumb = maxScroll > 0
      ? Math.min(track, Math.max(4, (p.scroll.viewport / p.scroll.total) * track))
      : track
    const travel = track - thumb
    const top = maxScroll ? Math.min(1, Math.max(0, p.scroll.top / maxScroll)) * travel : 0
    return { maxScroll, thumb, travel, top }
  })
  const release = () => {
    drag = undefined
    dragging.set(false)
  }
  const responder = PanResponder.create({
    onStartShouldSetPanResponder: () => true,
    onPanResponderGrant: () => {
      const { maxScroll, travel } = metrics()
      if (!travel) return
      drag = { top: p.scroll.top, scrollPerPoint: maxScroll / travel }
      dragging.set(true)
    },
    onPanResponderMove: (_, { dy }) => {
      if (!drag) return
      p.scrollTo(Math.min(metrics().maxScroll, Math.max(0, drag.top + dy * drag.scrollPerPoint)))
    },
    onPanResponderRelease: release,
    onPanResponderTerminate: release,
  })

  return <View testID="log-overview" class="relative shrink-0 overflow-hidden bg-editor" style={{ width: width() }}
    role="scrollbar" accessible
    accessibilityLabel={t("logOverview.label")}
    accessibilityValue={{
      min: 0, max: metrics().maxScroll, now: p.scroll.top,
      text: t("logOverview.line", { line: p.first + 1, total: p.lines.length }),
    }}
    onLayout={({ bounds }) => height.set(bounds.size.height)}
    onMouseEnter={() => hover.set(true)} onMouseLeave={() => hover.set(false)}
    onPress={({ position, clickCount }) => {
      if (!clickCount || !p.lines.length) return
      const { top, thumb, travel } = metrics()
      const { stride } = sampling()
      if (travel && position.y >= top && position.y < top + thumb) return
      const offsets = starts()
      const row = Math.min(offsets[p.lines.length] - 1, Math.max(0, Math.floor(position.y / rowHeight) * stride))
      const line = lineAt(row)
      const column = (row - offsets[line]) * columns()
      const code = p.lines[line].charCodeAt(column)
      p.jump(line, column > 0 && code >= 0xdc00 && code <= 0xdfff ? column - 1 : column)
    }}>
    <Canvas accessible={false} class="absolute inset-0" style={{ pointerEvents: "none" }}
      draw={ctx => {
        if (!p.lines.length) return
        const offsets = starts()
        const { rows, stride } = sampling()
        const count = columns()
        drawOverviewRows(ctx, rows, index => {
          const row = index * stride
          const line = lineAt(row)
          const start = (row - offsets[line]) * count
          return p.lines[line].slice(start, start + count)
        }, previewGutter)
      }} />
    <If when={metrics().travel > 0 && (hover() || dragging())}>
      <View testID="log-overview-thumb" accessible={false} class="absolute inset-x-0 bg-log-text/20"
        style={{ top: metrics().top, height: metrics().thumb }} {...responder.panHandlers} />
    </If>
  </View>
}
