// FlyEnv c39c72d plugins/ntp-server/render/Config.vue, two-column clock card.
import { Image, Text, View } from "nsh"
import { Button, DatePicker, NumberInput } from "nsh/base"
import { button } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { maxOffsetSeconds, type NtpSettings } from "../config"
import { localTime, selectedTime } from "./draft"
import { t } from "./lang"

const presets = [
  { label: "aheadWeek", seconds: 604800 },
  { label: "behindHours", seconds: -7200 },
  { label: "aheadYear", seconds: 31536000 },
]
const stepButton = "w-8 h-[30px] border-border bg-form-nav items-center justify-center disabled:opacity-50"
const action = "h-8 px-[15px] items-center justify-center border border-border bg-card hover:bg-accent focus-visible:outline"

function Offset(p: { seconds: number; set(value: number): void }) {
  return <View class="flex-row flex-wrap items-center gap-2">
    <NumberInput testID="ntp-offsetSeconds" accessibilityLabel={t("offsetSeconds")}
      value={Number.isFinite(p.seconds) ? p.seconds : null} min={-maxOffsetSeconds} max={maxOffsetSeconds} step={1}
      class="w-[150px] h-8 flex-row items-center rounded overflow-hidden border border-input focus-within:border-primary"
      inputClass="flex-1 text-center text-sm text-foreground"
      decrementButtonClass={stepButton + " border-r"} incrementButtonClass={stepButton + " border-l"}
      decrementButton={<Text class="text-base text-foreground">−</Text>}
      incrementButton={<Text class="text-base text-foreground">+</Text>}
      onChange={e => p.set(e.value ?? NaN)}
      onBlur={() => { if (Number.isFinite(p.seconds) && !Number.isInteger(p.seconds)) p.set(Math.round(p.seconds)) }} />
    <View class="flex-row">
      <Each of={presets} key={item => item.label}>{(preset, index) =>
        <Button testID={"ntp-" + preset().label} onPress={() => p.set(preset().seconds)}
          class={action + (index() === 0 ? " rounded-l" : index() === 2 ? " rounded-r -ml-px" : " -ml-px")}>
          <Text class="text-sm text-foreground">{t(preset().label)}</Text>
        </Button>
      }</Each>
    </View>
  </View>
}

function Frozen(p: { time: string; set(value: string): void }) {
  const local = () => localTime(p.time)
  return <View class="flex-row flex-wrap items-center gap-2">
    <DatePicker testID="ntp-frozenTime" accessibilityLabel={t("frozenTime")} value={local()}
      onChange={({ value }) => {
        const iso = typeof value === "string" && selectedTime(value)
        if (iso) p.set(iso)
      }}
      timePrecision="second" hourCycle="h23" cleanable={false} offset={8}
      class="h-8 w-[220px] flex-row items-center px-[11px] rounded border border-input hover:border-disabled focus-visible:border-primary"
      popupClass="bg-dialog border border-form-border shadow-lg rounded p-3"
      calendarClass="w-[280px]" headerClass="h-8 flex-row justify-between items-center" rowClass="flex-row justify-between"
      itemClass="min-w-8 h-8 px-1 text-sm text-dialog-foreground rounded hover:bg-primary/10 selected:bg-primary selected:text-primary-foreground focus-visible:outline"
      timeClass="mt-2 flex-row justify-center items-center border-t border-form-border pt-2"
      timeFieldClass="flex-row items-center" timeAccessibilityLabel={t("frozenTime")}
      segmentClass="rounded px-1 py-1 text-sm text-dialog-foreground focus:bg-primary/20"
      separatorClass="text-sm text-dialog-foreground"
      trigger={<View class="flex-row items-center gap-2">
        <Image src={icon("ntp-server")} class="size-3.5 tint-disabled" />
        <Text class="text-sm text-foreground">{local()?.replace("T", " ") ?? t("pickTime")}</Text>
      </View>} />
    <Text class="text-sm text-foreground">{t("localTimeZone")}</Text>
  </View>
}

export function Clock(p: { form: NtpSettings; width: number; change(patch: Partial<NtpSettings>): void }) {
  const offset = () => p.form.mode === "offset"
  return <View class="mt-4 rounded border border-border bg-card shadow-sm" style={{ width: p.width }}>
    <View class="h-[53.5px] px-3 justify-center border-b border-border">
      <Text class="text-sm text-foreground">{t(offset() ? "offsetSeconds" : "frozenTime")}</Text>
    </View>
    <View class="p-5">
      <If when={offset()} else={<Frozen time={p.form.frozenTime} set={frozenTime => p.change({ frozenTime })} />}>
        <Offset seconds={p.form.offsetSeconds} set={offsetSeconds => p.change({ offsetSeconds })} />
      </If>
    </View>
    <View class="h-[69px] border-t border-border px-5 items-start justify-center">
      <Button testID="ntp-resetRealTime" class={button + " " + action} onPress={() => p.change({ mode: "real" })}>
        <Text class="text-sm text-foreground">{t("resetRealTime")}</Text>
      </Button>
    </View>
  </View>
}
