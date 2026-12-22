import { Canvas, cleanup, computed, effect, keymap, PanResponder, signal, View, type Point, type ViewRef } from "nsh"
import { registerMessages, t } from "../../lang"
import { drawOverviewRows, previewLineHeight } from "../UI/OverviewCanvas"
import type { EditorFoldRange } from "nsh/base"

registerMessages("configOverview", {
  scrollbar: ["Configuration overview", "配置缩略图"],
  line: ["Line {line} of {total}", "第 {line} 行，共 {total} 行"],
})

export interface OverviewScroll {
  offset: Point
  size: { width: number; height: number }
  contentSize: { width: number; height: number }
}

const gutter = 8
const maxColumns = 120
const limit = (value: number, end: number) => Math.max(0, Math.min(value, end))

export function visibleRows(lineCount: number, folds: EditorFoldRange[]) {
  const hidden: { first: number; end: number }[] = []
  // NSH reports folds by start line. The header stays visible, including for nested ranges.
  for (const fold of folds) {
    const first = limit(fold.startLine + 1, lineCount)
    const end = limit(fold.endLine + 1, lineCount)
    if (first >= end) continue
    const previous = hidden.at(-1)
    if (previous && first <= previous.end) previous.end = Math.max(previous.end, end)
    else hidden.push({ first, end })
  }
  return {
    count: lineCount - hidden.reduce((count, range) => count + range.end - range.first, 0),
    toModel(row: number) {
      let model = row
      for (const range of hidden) {
        if (model < range.first) break
        model += range.end - range.first
      }
      return model
    },
    toDisplay(model: number) {
      let row = model
      for (const range of hidden) {
        if (model < range.first) break
        row -= Math.min(model + 1, range.end) - range.first
      }
      return row
    },
  }
}

export function ConfigurationOverview(p: {
  lines: string[]
  folds: EditorFoldRange[]
  firstVisible: number
  scroll: OverviewScroll
  lineHeight: number
  fontSize: number
  editorWidth: number
  scrollTo(top: number): void
}) {
  const railHeight = signal(0)
  const hover = signal(false)
  const focus = signal(false)
  const dragging = signal(false)
  let rail!: ViewRef
  let drag: { top: number; scrollPerPoint: number } | undefined
  const rows = computed(() => visibleRows(p.lines.length, p.folds))

  const geometry = computed(() => {
    const height = Math.min(railHeight(), rows().count * previewLineHeight)
    const viewport = p.scroll.size.height
    const maxTop = Math.max(0, p.scroll.contentSize.height - viewport)
    const top = limit(p.scroll.offset.y, maxTop)
    const sliderHeight = Math.min(height, Math.max(1, Math.floor(viewport / p.lineHeight * previewLineHeight)))
    const travel = Math.max(0, height - sliderHeight)
    const sliderTop = travel && maxTop ? top / maxTop * travel : 0
    const capacity = Math.ceil(height / previewLineHeight)
    // Keep the actual visible text under the slider. For long files the
    // overview window moves with the editor at one logical line per row.
    const first = limit(Math.floor(rows().toDisplay(p.firstVisible) - sliderTop / previewLineHeight),
      Math.max(0, rows().count - capacity))
    return { sliderTop, sliderHeight, top, travel, maxTop, first, capacity }
  })
  const width = () => {
    // Reserve space for the line-number gutter, overview and scrollbar in the
    // estimate of the full-width columns. The rail draws those at mini scale.
    const contentWidth = Math.max(0, p.editorWidth - 96)
    const visibleColumns = Math.floor(contentWidth / (p.fontSize * 0.56 + 1))
    return gutter + Math.max(40, Math.min(maxColumns, visibleColumns))
  }
  const move = (top: number) => p.scrollTo(limit(top, geometry().maxTop))
  const step = (delta: number) => move(geometry().top + delta)
  const withinSlider = (y: number) => {
    const { sliderTop, sliderHeight, travel, maxTop } = geometry()
    return travel > 0 && maxTop > 0 && y >= sliderTop && y < sliderTop + sliderHeight
  }
  const release = () => {
    drag = undefined
    dragging.set(false)
  }
  effect(() => {
    if (!focus()) return
    cleanup(keymap.bind({
      up: () => step(-p.lineHeight),
      down: () => step(p.lineHeight),
      pageup: () => step(-p.scroll.size.height),
      pagedown: () => step(p.scroll.size.height),
      home: () => move(0),
      end: () => move(geometry().maxTop),
    }, { when: "notEditing", repeat: true, forFocus: true }))
  })

  const thumb = PanResponder.create({
    onStartShouldSetPanResponder: () => true,
    onPanResponderGrant: () => {
      const { top, travel, maxTop } = geometry()
      if (!travel || !maxTop) return
      drag = { top, scrollPerPoint: maxTop / travel }
      dragging.set(true)
    },
    onPanResponderMove: (_, { dy }) => {
      if (drag) move(drag.top + dy * drag.scrollPerPoint)
    },
    onPanResponderRelease: release,
    onPanResponderTerminate: release,
  })

  return <View
    ref={rail}
    testID="config-overview"
    class="relative shrink-0 overflow-hidden bg-editor border-l border-log-text/10 focus-visible:ring-2 focus-visible:ring-ring"
    style={{ width: width() }}
    onLayout={({ bounds }) => railHeight.set(bounds.size.height)}
    accessible
    focusable={geometry().maxTop > 0}
    role="scrollbar"
    accessibilityLabel={t("configOverview.scrollbar")}
    accessibilityValue={{
      min: 0, max: geometry().maxTop, now: geometry().top,
      text: t("configOverview.line", { line: p.firstVisible + 1, total: p.lines.length }),
    }}
    accessibilityActions={[{ name: "increment" }, { name: "decrement" }]}
    onAccessibilityAction={({ actionName }) => {
      if (actionName === "increment") step(p.lineHeight)
      if (actionName === "decrement") step(-p.lineHeight)
    }}
    onFocusIn={() => focus.set(true)}
    onFocusOut={() => focus.set(false)}
    onMouseEnter={() => hover.set(true)}
    onMouseLeave={() => hover.set(false)}
    onPress={({ position, clickCount }) => {
      if (!clickCount || withinSlider(position.y)) return
      if (geometry().maxTop) rail?.focus()
      const { first } = geometry()
      const row = limit(first + Math.floor(position.y / previewLineHeight), rows().count - 1)
      move((row + 0.5) * p.lineHeight - p.scroll.size.height / 2)
    }}
    onWheel={({ delta, deltaMode }) => step(delta.y * (deltaMode === "lines" ? p.lineHeight : 1))}
  >
    <Canvas accessible={false} class="absolute inset-0" style={{ pointerEvents: "none" }}
      draw={(ctx, size) => {
        const { first, capacity } = geometry()
        const end = Math.min(rows().count, first + capacity)
        const columns = Math.min(maxColumns, Math.max(1, Math.floor(size.width - gutter)))
        drawOverviewRows(ctx, end - first, row => p.lines[rows().toModel(first + row)].slice(0, columns), gutter)
      }} />
    <If when={geometry().travel > 0 && geometry().maxTop > 0 && (hover() || focus() || dragging())}>
      <View testID="config-overview-thumb" accessible={false}
        class="absolute inset-x-0 bg-log-text/20"
        style={{ top: geometry().sliderTop, height: geometry().sliderHeight }}
        {...thumb.panHandlers} />
    </If>
  </View>
}
