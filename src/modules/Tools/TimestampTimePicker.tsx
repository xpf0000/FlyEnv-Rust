import { effect, Overlay, Scroll, Text, View, type ScrollRef, type ViewRef } from "nsh"
import { Button } from "nsh/base"
import { toolText as tr } from "./lang"
import type { LocalDate } from "./TimestampDate"

const units = ["hours", "minutes", "seconds"] as const
type Unit = typeof units[number]
const counts: Record<Unit, number> = { hours: 24, minutes: 60, seconds: 60 }
const labels: Record<Unit, string> = { hours: "calendarHour", minutes: "calendarMinute", seconds: "calendarSecond" }
const itemHeight = 32

function Spinner(p: { unit: Unit; value: number; onPick(value: number): void }) {
  const count = counts[p.unit]
  const initialOffset = p.value * itemHeight
  let centered = p.value
  let scroll!: ScrollRef

  effect(() => {
    const value = p.value
    if (value === centered) return
    centered = value
    scroll?.scrollTo({ y: value * itemHeight, animated: false })
  })

  return <Scroll ref={scroll} testID={`timestamp-clock-${p.unit}`} accessibilityLabel={tr(labels[p.unit])}
    class="h-[192px] min-w-0 flex-1" scrollbar={false}
    contentOffset={{ y: initialOffset }} snapToInterval={itemHeight} bounces={false}
    onScroll={({ offset }) => {
      const value = Math.min(count - 1, Math.max(0, Math.round(offset.y / itemHeight)))
      if (value === centered) return
      centered = value
      p.onPick(value)
    }}>
    <View class="h-20 shrink-0" />
    {Array.from({ length: count }, (_, value) => <Button testID={`timestamp-clock-${p.unit}-${value}`}
      selected={p.value === value} focusable={false}
      class="group h-8 shrink-0 items-center justify-center hover:bg-accent"
      onPress={() => {
        p.onPick(value)
        centered = p.value
        scroll.scrollTo({ y: itemHeight * centered, animated: false })
      }}>
      <Text class="text-xs text-foreground group-selected:font-bold">
        {String(value).padStart(2, "0")}
      </Text>
    </Button>)}
    <View class="h-20 shrink-0" />
  </Scroll>
}

export function TimestampTimePicker(p: {
  anchor: ViewRef
  value: LocalDate
  onChange(unit: Unit, value: number): void
  onClose(action: "apply" | "cancel" | "dismiss"): void
  onEscape(): void
}) {
  const parts = () => ({ hours: p.value.wall.getUTCHours(), minutes: p.value.wall.getUTCMinutes(), seconds: p.value.wall.getUTCSeconds() })
  return <Overlay anchor={p.anchor} placement="bottom" align="start" offset={5} margin={10}
    onPressOutside={() => p.onClose("dismiss")} onCancel={p.onEscape}
    class="w-[180px] rounded-[2px] border border-border bg-popover shadow-md">
    <View class="h-[192px] flex-row">
      {units.map((unit) => <Spinner unit={unit} value={parts()[unit]} onPick={(value) => p.onChange(unit, value)} />)}
      <View style={{ pointerEvents: "none" }} class="absolute left-5 right-5 top-20 h-8 border-y border-border" />
    </View>
    <View class="h-9 flex-row items-center justify-end gap-2 border-t border-border px-2">
      <Button testID="timestamp-clock-cancel" class="h-7 items-center justify-center rounded px-2 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
        onPress={() => p.onClose("cancel")}>
        <Text class="text-xs text-foreground">{tr("calendarCancel")}</Text>
      </Button>
      <Button testID="timestamp-clock-confirm" class="h-7 items-center justify-center rounded px-2 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
        onPress={() => p.onClose("apply")}>
        <Text class="text-xs font-bold text-primary">{tr("calendarConfirm")}</Text>
      </Button>
    </View>
  </Overlay>
}
