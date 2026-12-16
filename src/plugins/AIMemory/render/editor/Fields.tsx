import { Image, reduceMotion, Scroll, Text, View, windowSize, type JSX } from "nsh"
import { Button, DatePicker, Dialog, Input } from "nsh/base"
import { button } from "../../../../components/UI"
import { icon } from "../../../../components/UI/icons"
import { t } from "../../../../lang"
import { MemoryManager as manager } from "../manager"
import { MemoryT as T } from "../lang"
import Clock from "./Clock.svg"
import { localTime } from "./model"

export function writeBlocked() {
  return manager.mutation?.status === "running" || manager.mutation?.result?.outcome === "unknown"
}

export function Action(p: {
  id: string; label: string; primary?: boolean; small?: boolean; busy?: boolean
  disabled?: boolean; onPress(): void
}) {
  return <Button testID={p.id} accessibilityLabel={p.label} accessibilityState={{busy: !!p.busy}}
    disabled={p.disabled || p.busy} onPress={p.onPress}
    class={button + " rounded flex-row shrink-0 border " + (p.small ? "h-6 px-[11px] " : "h-8 px-[15px] ") +
      (p.primary ? "bg-primary border-primary hover:bg-primary-hover" :
        p.small ? "border-transparent hover:bg-primary/10" : "border-form-border hover:border-primary hover:bg-primary/10")}>
    <If when={p.busy}>
      <Image src={icon("Loading")} class={"mr-1 size-3.5 " +
        (p.primary ? "tint-primary-foreground" : "tint-dialog-foreground") + (reduceMotion() ? "" : " animate-spin")} />
    </If>
    <Text class={(p.small ? "text-xs " : "text-sm ") + (p.primary ? "text-primary-foreground" : "text-dialog-foreground")}>
      {p.label}
    </Text>
  </Button>
}

export function FormDialog(p: {
  id: string; title: string; width: number; saveID: string; children: JSX.Element
  onSave(): void; onClose(): void
}) {
  const top = () => Math.round(windowSize().height * 0.15)
  return <Dialog open testID={p.id} accessibilityLabel={p.title} animation={reduceMotion() ? "none" : "fade"}
    onOpenChange={({open}) => { if (!open) p.onClose() }} backdropClass="bg-black/50"
    class="mx-auto mb-auto rounded bg-dialog p-4 shadow-lg"
    style={{width: Math.min(p.width, windowSize().width * 0.94), marginTop: top()}}>
    <View class="flex-row h-[41.5px] justify-between items-start">
      <Text class="flex-1 text-lg text-dialog-foreground leading-6">{p.title}</Text>
      <Button testID={p.id + "-close"} accessibilityLabel={T("close")} onPress={p.onClose}
        class={button + " group -mr-4 -mt-4 size-12"}>
        <Image src={icon("close")} class="size-3 tint-disabled group-hover:tint-primary" />
      </Button>
    </View>
    <Scroll testID={p.id + "-body"} style={{maxHeight: windowSize().height - top() - 137.5}}>
      {p.children}
    </Scroll>
    <View class="mt-4 flex-row justify-end gap-3">
      <Action id={p.id + "-cancel"} label={T("cancel")} onPress={p.onClose} />
      <Action id={p.saveID} primary label={T("save")} busy={manager.mutation?.status === "running"}
        disabled={writeBlocked()} onPress={p.onSave} />
    </View>
  </Dialog>
}

export function Label(p: { name: string; required?: boolean; error?: string; children: JSX.Element }) {
  return <View class="min-w-0">
    <View class="h-[22px] mb-2 flex-row items-center gap-1">
      <If when={p.required}><Text class="text-sm text-error-label">*</Text></If>
      <Text class="text-sm text-dialog-foreground">{T(p.name)}</Text>
    </View>
    {p.children}
    <View class="h-[18px]">
      <If when={!!p.error}><Text class="text-xs text-error-label">{p.error}</Text></If>
    </View>
  </View>
}

export function Field(p: {
  name: string; id: string; value: string; rows?: number; max?: number; placeholder?: string
  required?: boolean; error?: string; onChange(value: string): void; onSubmit?(): void
}) {
  return <Label name={p.name} required={p.required} error={p.error}>
    <Input testID={p.id} accessibilityLabel={T(p.name)} value={p.value} autoCorrect={false}
      placeholder={p.placeholder ? T(p.placeholder) : ""} maxLength={p.max} multiline={!!p.rows}
      class={"rounded border px-[10px] text-sm leading-[21px] text-dialog-foreground bg-dialog " +
        (p.error ? "border-error-label " : "border-form-border hover:border-disabled focus:border-primary ") +
        (p.rows ? "py-[5px]" : "h-8")}
      style={{height: p.rows ? p.rows * 21 + 10 : 32}}
      onChange={({value}) => p.onChange(value)} onSubmit={() => p.onSubmit?.()} />
  </Label>
}

export function TimeField(p: { name: string; id: string; value: string; onChange(value: string): void }) {
  const local = () => localTime(p.value)
  return <Label name={p.name}>
    <DatePicker testID={p.id} accessibilityLabel={T(p.name)} value={local()}
      onChange={({value}) => p.onChange(typeof value === "string" ? value.length === 10 ? value + "T00:00:00" : value : "")}
      timePrecision="second" hourCycle="h23" cleanable placement="bottom" offset={8}
      class="h-8 flex-row items-center justify-between px-[10px] rounded border border-form-border hover:border-disabled focus-visible:border-primary"
      popupClass="bg-dialog border border-form-border shadow-lg rounded p-3"
      calendarClass="w-[280px]" headerClass="h-8 flex-row justify-between items-center" rowClass="flex-row justify-between"
      itemClass="min-w-8 h-8 px-1 text-sm text-dialog-foreground rounded hover:bg-primary/10 selected:bg-primary selected:text-primary-foreground focus-visible:outline"
      timeClass="mt-2 flex-row justify-center items-center border-t border-form-border pt-2"
      timeFieldClass="flex-row items-center" timeAccessibilityLabel={T(p.name)}
      segmentClass="rounded px-1 py-1 text-sm text-dialog-foreground focus:bg-primary/20"
      separatorClass="text-sm text-dialog-foreground"
      clearButtonAccessibilityLabel={t("clear")} clearButtonClass="size-5 justify-center items-center"
      clearButton={<Image src={icon("close")} class="size-3 tint-disabled" />}
      trigger={<View class="flex-row items-center gap-2 min-w-0 flex-1">
        <Image src={Clock} class="size-3.5 tint-disabled" />
        <Text class="text-sm text-dialog-foreground">{local()?.replace("T"," ") ?? ""}</Text>
      </View>} />
  </Label>
}
