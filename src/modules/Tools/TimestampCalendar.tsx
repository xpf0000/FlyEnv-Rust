import { batch, effect, Overlay, signal, Text, untracked, View, windowSize, type KeyEvent, type ViewRef } from "nsh"
import { Button, Input } from "nsh/base"
import { toolText as tr } from "./lang"
import { TimestampTimePicker } from "./TimestampTimePicker"
import { formatLocalDate, fromEpoch, localDate, type LocalDate } from "./TimestampDate"

type Panel = "date" | "month" | "year"
const dateKeys = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown", "Enter", "Space"]
const hover = "items-center justify-center rounded hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
const panelWidth = 322
const datePanelHeight = 424
const gap = 12

function shiftDay(date: LocalDate, days: number) {
  return localDate(date.wall.getUTCFullYear(), date.wall.getUTCMonth(), date.wall.getUTCDate() + days,
    date.wall.getUTCHours(), date.wall.getUTCMinutes(), date.wall.getUTCSeconds())
}

function shiftMonth(date: LocalDate, months: number) {
  const year = date.wall.getUTCFullYear()
  const month = date.wall.getUTCMonth() + months
  const lastDay = new Date(Date.UTC(year, month + 1, 0)).getUTCDate()
  return localDate(year, month, Math.min(date.wall.getUTCDate(), lastDay),
    date.wall.getUTCHours(), date.wall.getUTCMinutes(), date.wall.getUTCSeconds(), 0)
}

function gridStart(date: LocalDate) {
  const first = localDate(date.wall.getUTCFullYear(), date.wall.getUTCMonth(), 1)
  return shiftDay(first, -(first.wall.getUTCDay() || 7))
}

function clockParts(value: string) {
  // The original parses the clock separately, then copies the normalized
  // fields onto the date currently shown in the panel.
  const match = /^(\d{1,2})\D+(\d{1,2})\D+(\d{1,2})/.exec(value.trim())
  if (!match) return
  const today = fromEpoch(Date.now())
  const time = localDate(today.wall.getUTCFullYear(), today.wall.getUTCMonth(), today.wall.getUTCDate(),
    Number(match[1]), Number(match[2]), Number(match[3]))
  return [time.wall.getUTCHours(), time.wall.getUTCMinutes(), time.wall.getUTCSeconds()] as const
}

function CalendarInput(p: {
  id: string
  label: string
  value: string
  revision: number
  commit(value: string): boolean
  onFocus?: () => void
}) {
  const draft = signal<string | null>(null)
  effect(() => {
    if (p.revision) draft.set(null)
  })
  function submit() {
    const value = draft()
    if (value !== null && p.commit(value)) draft.set(null)
  }
  return <Input testID={p.id} accessibilityLabel={p.label} placeholder={p.label}
    class="h-6 min-w-0 flex-1 rounded border border-input bg-card px-[7px] text-xs text-foreground focus:border-primary"
    autoCorrect={false} value={draft() ?? p.value} submitBehavior="submit"
    onFocus={p.onFocus}
    onChange={({ value }) => draft.set(value)} onSubmit={submit} onBlur={submit} />
}

export function TimestampCalendar(p: {
  anchor(): ViewRef
  open: boolean
  value: string
  epoch: number | undefined
  focusRequest: number
  parseDate(value: string): LocalDate | undefined
  onPick(epoch: number | undefined): void
  onDismiss(): void
  onClose(restoreFocus: boolean): void
}) {
  const initial = fromEpoch(p.epoch ?? Date.now())
  const shown = signal(initial)
  const panel = signal<Panel>("date")
  const revision = signal(0)
  const timeOpen = signal(false)
  let timeAnchor!: ViewRef
  let timeBeforeOpen: number | undefined
  const today = formatLocalDate(fromEpoch(Date.now())).slice(0, 10)
  const placement = signal<"top" | "bottom" | "left" | "right">("bottom")
  const tableReady = signal(false)
  let table!: ViewRef

  const year = () => shown().wall.getUTCFullYear()
  const month = () => shown().wall.getUTCMonth()
  const decade = () => Math.floor(year() / 10) * 10
  const yearLabel = (value: number) => tr("calendarYear").replace("{year}", String(value))
  const monthLabel = (value: number, short: boolean) => tr(short ? "calendarMonthsShort" : "calendarMonths").split("|")[value]
  const chosenDay = () => p.value.slice(0, 10)
  const dayAt = (row: number, column: number) => shiftDay(gridStart(shown()), row * 7 + column)

  effect(() => {
    if (!p.open) return
    const size = windowSize()
    let current = true
    void p.anchor()?.measure().then((result) => {
      if (!current || !result) return
      const { x, y } = result.pagePosition
      const { width, height } = result.bounds.size
      if (size.height - y - height >= datePanelHeight + gap) placement.set("bottom")
      else if (y >= datePanelHeight + gap) placement.set("top")
      else if (size.width - x - width >= panelWidth + gap) placement.set("right")
      else if (x >= panelWidth + gap) placement.set("left")
      else placement.set("bottom")
    })
    return () => { current = false }
  })

  let syncedValue = p.epoch
  effect(() => {
    const value = p.epoch
    if (value === syncedValue) return
    syncedValue = value
    shown.set(fromEpoch(value ?? Date.now()))
  })

  function commit(date: LocalDate) {
    batch(() => {
      shown.set(date)
      revision.update((value) => value + 1)
      p.onPick(date.epoch)
    })
  }

  function focusTable() {
    if (panel() === "date" && chosenDay().slice(0, 7) !== formatLocalDate(shown()).slice(0, 7)) {
      chooseDay(localDate(year(), month(), 1))
    }
    table?.focus()
  }

  effect(() => {
    if (!p.open) {
      tableReady.set(false)
      timeOpen.set(false)
    }
    else if (p.focusRequest && tableReady()) untracked(focusTable)
  })

  function showPanel(next: Panel) {
    panel.set(next)
    focusTable()
  }

  function chooseDay(date: LocalDate) {
    if (p.value) {
      const selected = fromEpoch(p.epoch!)
      date = localDate(date.wall.getUTCFullYear(), date.wall.getUTCMonth(), date.wall.getUTCDate(),
        selected.wall.getUTCHours(), selected.wall.getUTCMinutes(), selected.wall.getUTCSeconds())
    }
    commit(date)
  }

  function chooseYear(value: number) {
    commit(shiftMonth(shown(), (value - year()) * 12))
    showPanel("month")
  }

  function chooseMonth(value: number) {
    const clock = shown()
    commit(localDate(year(), value, 1, clock.wall.getUTCHours(), clock.wall.getUTCMinutes(), clock.wall.getUTCSeconds()))
    showPanel("date")
  }

  function editDate(value: string) {
    const local = p.parseDate(value)
    if (!local) return false
    const date = local
    const clock = shown()
    commit(localDate(date.wall.getUTCFullYear(), date.wall.getUTCMonth(), date.wall.getUTCDate(),
      clock.wall.getUTCHours(), clock.wall.getUTCMinutes(), clock.wall.getUTCSeconds()))
    return true
  }

  function editTime(value: string) {
    const parts = clockParts(value)
    if (!parts) return false
    const date = shown()
    commit(localDate(date.wall.getUTCFullYear(), date.wall.getUTCMonth(), date.wall.getUTCDate(), ...parts))
    timeOpen.set(false)
    return true
  }

  function openTime() {
    if (timeOpen()) return
    timeBeforeOpen = p.epoch
    timeOpen.set(true)
  }

  function pickTime(unit: "hours" | "minutes" | "seconds", value: number) {
    const clock = shown()
    commitClock(localDate(clock.wall.getUTCFullYear(), clock.wall.getUTCMonth(), clock.wall.getUTCDate(),
      unit === "hours" ? value : clock.wall.getUTCHours(),
      unit === "minutes" ? value : clock.wall.getUTCMinutes(),
      unit === "seconds" ? value : clock.wall.getUTCSeconds(), 0))
  }

  function commitClock(clock: LocalDate) {
    const date = fromEpoch(p.epoch ?? clock.epoch)
    commit(localDate(date.wall.getUTCFullYear(), date.wall.getUTCMonth(), date.wall.getUTCDate(),
      clock.wall.getUTCHours(), clock.wall.getUTCMinutes(), clock.wall.getUTCSeconds(), 0))
  }

  function closeTime(action: "apply" | "cancel" | "dismiss") {
    timeOpen.set(false)
    if (action === "apply") commitClock(shown())
    if (action === "cancel" && timeBeforeOpen !== undefined) commitClock(fromEpoch(timeBeforeOpen))
    else if (action === "cancel" && p.value) p.onPick(undefined)
  }

  function confirm(useNow: boolean) {
    commit(useNow || p.epoch === undefined ? fromEpoch(Date.now()) : fromEpoch(p.epoch))
    p.onClose(true)
  }

  function tableKey({ key }: KeyEvent) {
    const mode = panel()
    if (key === "Enter" || key === " ") {
      if (mode === "year") chooseYear(year())
      else if (mode === "month") chooseMonth(month())
      else {
        commit(shown())
        p.onClose(true)
      }
      return
    }
    const date = shown()
    const columns = mode === "date" ? 7 : 4
    const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -columns, ArrowDown: columns }[key]
    if (step !== undefined) {
      if (mode === "date") commit(shiftDay(date, step))
      else commit(localDate(year() + (mode === "year" ? step : 0), month() + (mode === "month" ? step : 0),
        date.wall.getUTCDate(), date.wall.getUTCHours(), date.wall.getUTCMinutes(), date.wall.getUTCSeconds()))
    } else if (mode === "date") {
      if (key === "Home") commit(shiftDay(date, -date.wall.getUTCDay()))
      if (key === "End") commit(shiftDay(date, 6 - date.wall.getUTCDay()))
      if (key === "PageUp") commit(shiftDay(date, -new Date(Date.UTC(year(), month(), 0)).getUTCDate()))
      if (key === "PageDown") commit(shiftDay(date, new Date(Date.UTC(year(), month() + 1, 0)).getUTCDate()))
    }
  }

  function arrow(id: string, label: string, icon: string, move: () => void) {
    return <Button testID={`timestamp-calendar-${id}`} accessibilityLabel={label}
      class={`size-6 ${hover}`} onPress={move}>
      <Text class="text-sm text-foreground">{icon}</Text>
    </Button>
  }

  function dayCell(row: number, column: number) {
    const day = () => dayAt(row, column)
    const iso = () => formatLocalDate(day()).slice(0, 10)
    const inside = () => day().wall.getUTCMonth() === month()
    const selected = () => inside() && iso() === chosenDay()
    return <Button accessibilityLabel={iso()} selected={selected()} focusable={false}
      class="min-w-0 flex-1 items-center justify-center group hover:bg-accent"
      onPress={() => chooseDay(day())}>
      <View class="size-6 items-center justify-center rounded-full group-selected:bg-primary">
        <Text class={`text-xs group-selected:text-primary-foreground ${!inside() ? "text-muted-foreground" : iso() === today ? "font-semibold text-primary" : "text-foreground"}`}>
          {day().wall.getUTCDate()}
        </Text>
      </View>
    </Button>
  }

  function periodCell(value: () => number, label: () => string, selected: () => boolean, pick: (value: number) => void) {
    return <Button accessibilityLabel={label()} selected={selected()} focusable={false}
      class={`group h-12 min-w-0 flex-1 ${hover}`} onPress={() => pick(value())}>
      <Text class="text-sm text-foreground group-selected:font-semibold group-selected:text-primary">{label()}</Text>
    </Button>
  }

  const days = [0, 1, 2, 3, 4, 5, 6]
  const rows = [0, 1, 2]
  const periods = [0, 1, 2, 3]
  return <If when={p.open}><Overlay anchor={p.anchor()} placement={placement()} align={placement() === "right" || placement() === "left" ? "center" : "start"}
    offset={gap} margin={10} onPressOutside={p.onDismiss} onCancel={() => p.onClose(true)}
    class="w-[322px] rounded border border-border bg-popover shadow-md">
    <View class="flex-row gap-[10px] border-b border-border px-[10px] pt-3 pb-[6px]">
      <CalendarInput id="timestamp-calendar-date" label={tr("calendarDate")} value={chosenDay()} revision={revision()}
        commit={editDate} />
      <View ref={timeAnchor} class="min-w-0 flex-1">
        <CalendarInput id="timestamp-calendar-time" label={tr("calendarTime")} value={p.value.slice(11)} revision={revision()}
          commit={editTime} onFocus={openTime} />
      </View>
      <If when={timeOpen()}>
        <TimestampTimePicker anchor={timeAnchor} value={shown()} onChange={pickTime}
          onClose={closeTime} onEscape={() => p.onClose(true)} />
      </If>
    </View>
    <View class="h-[55px] flex-row items-center justify-between px-3">
      <View class="w-12 flex-row">
        {arrow("previous-year", tr("calendarPreviousYear"), "«", () => shown.set(shiftMonth(shown(), panel() === "year" ? -120 : -12)))}
        <If when={panel() === "date"}>
          {arrow("previous-month", tr("calendarPreviousMonth"), "‹", () => shown.set(shiftMonth(shown(), -1)))}
        </If>
      </View>
      <View class="flex-row items-center gap-1">
        <Button testID="timestamp-calendar-year" class={`h-8 px-[5px] ${hover}`} onPress={() => showPanel("year")}>
          <Text class="text-base font-medium text-foreground">
            {panel() === "year" ? `${yearLabel(decade())} - ${yearLabel(decade() + 9)}` : yearLabel(year())}
          </Text>
        </Button>
        <If when={panel() === "date"}>
          <Button testID="timestamp-calendar-month" class={`h-8 px-[5px] ${hover}`} onPress={() => showPanel("month")}>
            <Text class="text-base font-medium text-foreground">{monthLabel(month(), false)}</Text>
          </Button>
        </If>
      </View>
      <View class="w-12 flex-row justify-end">
        <If when={panel() === "date"}>
          {arrow("next-month", tr("calendarNextMonth"), "›", () => shown.set(shiftMonth(shown(), 1)))}
        </If>
        {arrow("next-year", tr("calendarNextYear"), "»", () => shown.set(shiftMonth(shown(), panel() === "year" ? 120 : 12)))}
      </View>
    </View>
    <View ref={table} focusable captureKeys={dateKeys} onKeyDown={tableKey} onLayout={() => tableReady.set(true)} role="group"
      accessibilityLabel={tr("calendar")} class="mx-[14px] rounded focus-visible:ring-2 focus-visible:ring-ring">
      <If when={panel() === "date"}>
        <View class="h-[42px] flex-row items-center border-b border-border">
          {tr("calendarWeekdays").split("|").map((label) => <View class="flex-1 items-center">
            <Text class="text-xs text-foreground">{label}</Text>
          </View>)}
        </View>
        {[0, 1, 2, 3, 4, 5].map((row) => <View class="h-[38px] flex-row">
          {days.map((day) => dayCell(row, day))}
        </View>)}
      </If>
      <If when={panel() === "month"}>
        {rows.map((row) => <View class="flex-row">
          {periods.map((item) => {
            const index = row * 4 + item
            return periodCell(() => index, () => monthLabel(index, true),
              () => Number(p.value.slice(0, 4)) === year() && Number(p.value.slice(5, 7)) === index + 1, chooseMonth)
          })}
        </View>)}
      </If>
      <If when={panel() === "year"}>
        {rows.map((row) => <View class="flex-row">
          {periods.map((item) => {
            const index = row * 4 + item
            if (index > 9) return <View class="flex-1" />
            const value = () => decade() + index
            return periodCell(value, () => String(value()), () => Number(p.value.slice(0, 4)) === value(), chooseYear)
          })}
        </View>)}
      </If>
    </View>
    <If when={panel() === "date"}>
      <View class="mt-[14px] flex-row justify-end gap-3 border-t border-border px-3 py-2">
        <Button testID="timestamp-calendar-now" onPress={() => confirm(true)} class={`h-6 px-3 ${hover}`}>
          <Text class="text-xs font-medium text-foreground">{tr("calendarNow")}</Text>
        </Button>
        <Button testID="timestamp-calendar-confirm" onPress={() => confirm(false)}
          class={`h-6 border border-input px-3 ${hover}`}>
          <Text class="text-xs font-medium text-foreground">{tr("calendarConfirm")}</Text>
        </Button>
      </View>
    </If>
  </Overlay></If>
}
