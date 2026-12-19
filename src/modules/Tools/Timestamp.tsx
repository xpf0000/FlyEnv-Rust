import { cleanup, effect, Image, keymap, Scroll, signal, Text, View, type InputRef, type ViewRef } from "nsh"
import { Button, Input } from "nsh/base"
import backIcon from "../../../assets/icons/tools/back.svg"
import timeIcon from "../../../assets/icons/time.svg"
import clockIcon from "../../../assets/icons/element-plus/Clock.svg"
import closeIcon from "../../../assets/icons/close.svg"
import { ChoiceField } from "../../components/UI"
import { t } from "../../lang"
import { copyValue } from "./Client"
import { TimestampCalendar } from "./TimestampCalendar"
import { formatLocalDate, fromEpoch, localDate } from "./TimestampDate"
import { toolText as tr } from "./lang"

const field = "h-8 min-w-0 flex-1 rounded border border-input bg-background px-2 text-sm text-foreground"
const conversionRow = "my-5 flex-row items-center justify-between gap-5 md:gap-6 xl:gap-16"
const column = "min-w-0 max-w-[345px] flex-1 flex-row items-center"
function parseLocalDate(value: string) {
  // The original picker tries its display format before the general date parser.
  const formatted = /^(\d{4})[-/.](\d{2})[-/.](\d{2})[Tt\s](\d{1,2}):(\d{1,2}):(\d{1,2})/.exec(value)
  const match = formatted ?? /^(\d{4})[-/]?(\d{1,2})?[-/]?(\d{0,2})[Tt\s]*(\d{1,2})?:?(\d{1,2})?:?(\d{1,2})?[.:]?(\d+)?$/.exec(value)
  const date = match
    ? localDate(
        Number(match[1]), Math.max((Number(match[2]) || 1) - 1, 0), Math.max(Number(match[3]) || 1, 1),
        match[4] ? Number(match[4]) : 0, match[5] ? Number(match[5]) : 0, match[6] ? Number(match[6]) : 0,
        Number((match[7] || "0").slice(0, 3)),
      )
    : fromEpoch(new Date(value).valueOf())
  if (!Number.isFinite(date.epoch)) return
  return date
}

function Unit(p: { id: string; value: string; onChange(value: string): void }) {
  return <View class="w-24 max-w-24 shrink-0">
    <ChoiceField id={p.id} value={p.value} onChange={p.onChange} label={tr("timestampUnit")} fill dropdown
      items={[
        { value: "seconds", title: tr("seconds") },
        { value: "milliseconds", title: tr("milliseconds") },
      ]} />
  </View>
}

function ConversionArrow() {
  return <Image src={backIcon} class="size-6 shrink-0 rotate-180 tint-foreground" />
}

function TimestampPage() {
  const current = signal(Math.round(Date.now() / 1000))
  const timestamp = signal("")
  const sourceUnit = signal("seconds")
  const dateEpoch = signal<number | undefined>(undefined)
  const date = () => {
    const epoch = dateEpoch()
    return epoch === undefined ? "" : formatLocalDate(fromEpoch(epoch))
  }
  const dateDraft = signal("")
  const targetUnit = signal("seconds")
  const calendarOpen = signal(false)
  const calendarFocus = signal(0)
  const inputFocused = signal(false)
  let dateAnchor!: ViewRef
  let dateInput!: InputRef
  let restoringFocus = false
  let focusTimer: ReturnType<typeof setTimeout> | undefined
  cleanup(() => clearTimeout(focusTimer))

  effect(() => {
    const update = () => current.set(Math.round(Date.now() / 1000))
    update()
    const timer = setInterval(update, 1000)
    return () => clearInterval(timer)
  })

  const dateResult = () => {
    const value = Number.parseInt(timestamp())
    if (Number.isNaN(value)) return ""
    const epoch = sourceUnit() === "seconds" ? value * 1000 : value
    const { wall } = fromEpoch(epoch)
    return Number.isFinite(wall.valueOf())
      ? wall.toLocaleString(undefined, { timeZone: "UTC" })
      : new Date(epoch).toLocaleString()
  }
  const timestampResult = () => {
    const value = dateEpoch()
    if (value === undefined) return ""
    return String(targetUnit() === "seconds" ? Math.floor(value / 1000) : value)
  }
  function setDate(epoch: number | undefined) {
    dateEpoch.set(epoch)
    dateDraft.set(date().replace("T", " "))
  }
  function commitDateDraft() {
    const value = dateDraft()
    if (value === date().replace("T", " ")) return true
    const local = parseLocalDate(value)
    if (value !== "" && !local) return false
    setDate(local?.epoch)
    return true
  }
  function closeCalendar(focus: boolean) {
    calendarOpen.set(false)
    calendarFocus.set(0)
    dateDraft.set(date().replace("T", " "))
    if (focus) {
      restoringFocus = true
      clearTimeout(focusTimer)
      focusTimer = setTimeout(() => { if (!calendarOpen()) dateInput?.focus() }, 0)
    }
  }
  function focusCalendarInput() {
    inputFocused.set(true)
    if (!restoringFocus) calendarOpen.set(true)
    restoringFocus = false
  }
  function blurCalendarInput() {
    inputFocused.set(false)
    restoringFocus = false
    if (!calendarOpen() && !commitDateDraft()) dateDraft.set(date().replace("T", " "))
  }

  effect(() => {
    if (!inputFocused()) return
    return keymap.bind("arrowdown", () => {
      calendarOpen.set(true)
      calendarFocus.update((value) => value + 1)
    }, { when: "always" })
  })

  return <Scroll testID="timestamp-scroll" class="min-h-0 flex-1">
    <View class="px-4">
      <View class="my-5 items-center">
        <Text class="text-sm text-foreground">Current Unix Timestamp</Text>
        <View testID="timestamp-current" selectable focusable role="button"
          accessibilityLabel={"Current Unix Timestamp, " + current() + ", " + t("copy")}
          onPress={({ clickCount }) => { if (clickCount === 2) copyValue(String(current())) }}
          class="my-5 ml-7 rounded focus-visible:ring-2 focus-visible:ring-ring">
          <Text class="text-[50px] text-success">{current()}</Text>
        </View>
      </View>
      <View class={conversionRow}>
        <View class={column}>
          <Input testID="timestamp-to-date-input" accessibilityLabel="Unix Timestamp" class={field}
            placeholder="Unix Timestamp" value={timestamp()} autoCorrect={false}
            onChange={({ value }) => timestamp.set(value)} />
          <Unit id="timestamp-to-date-unit" value={sourceUnit()} onChange={sourceUnit.set} />
        </View>
        <ConversionArrow />
        <View class={column}>
          <Input testID="timestamp-to-date-result" accessibilityLabel="Date time string" class={field}
            placeholder="Date time string" value={dateResult()} readonly />
        </View>
      </View>
      <View class={conversionRow}>
        <View class={column}>
          <View ref={dateAnchor} class="relative min-w-0 flex-1">
            <Input ref={dateInput} testID="timestamp-date-input" accessibilityLabel="Date time"
              class={field + " pl-8 pr-8 focus:border-primary"} placeholder="Date time"
              value={dateDraft()} autoCorrect={false} submitBehavior="submit"
              onFocus={focusCalendarInput} onBlur={blurCalendarInput}
              onChange={({ value }) => {
                dateDraft.set(value)
                calendarOpen.set(true)
              }}
              captureKeys={["Escape"]}
              onKeyDown={({ key }) => {
                if (key === "Escape") closeCalendar(false)
              }}
              onSubmit={() => {
                if (!calendarOpen()) calendarOpen.set(true)
                else if (commitDateDraft()) closeCalendar(false)
              }} />
            <Button testID="timestamp-calendar" accessibilityLabel={tr("calendar")}
              class="absolute left-0 top-0 h-8 w-8 items-center justify-center rounded focus-visible:ring-2 focus-visible:ring-ring"
              onPress={() => {
                dateInput?.focus()
                calendarOpen.set(true)
              }}>
              <Image src={clockIcon} class="size-4 tint-muted-foreground" />
            </Button>
            <If when={Boolean(date())}>
              <Button testID="timestamp-clear-date" accessibilityLabel="Clear date and time"
                class="absolute right-0 top-0 h-8 w-8 items-center justify-center rounded hover:bg-accent"
                onPress={() => { setDate(undefined); closeCalendar(false) }}>
                <Image src={closeIcon} class="size-4 tint-muted-foreground" />
              </Button>
            </If>
            <TimestampCalendar anchor={() => dateAnchor} open={calendarOpen()} value={date()} epoch={dateEpoch()} focusRequest={calendarFocus()}
              parseDate={(value) => parseLocalDate(/^\d{4}[-/.]\d{2}[-/.]\d{2}/.exec(value)?.[0].replaceAll(".", "-") ?? value)}
              onPick={setDate} onDismiss={() => { commitDateDraft(); closeCalendar(false) }} onClose={closeCalendar} />
          </View>
        </View>
        <ConversionArrow />
        <View class={column}>
          <Input testID="timestamp-to-unix-result" accessibilityLabel="Unix Timestamp result" class={field}
            placeholder="Unix Timestamp" value={timestampResult()} readonly />
          <Unit id="timestamp-from-date-unit" value={targetUnit()} onChange={targetUnit.set} />
        </View>
      </View>
    </View>
  </Scroll>
}

export const timestampTool = {
  id: "Timestamp", icon: timeIcon, category: "converter", label: () => tr("timestamp"), page: () => <TimestampPage />,
}
