// Field, grid, and footer from c39c72d render/settings/settings.css.
import { signal, Text, View, type JSX } from "nsh"
import { AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger, Button, Input, NumberInput, Select } from "nsh/base"
import { font, button } from "../../../../src/components/UI"
import { LlamaCppT as T } from "../lang"

export const fieldClass = "w-full min-w-0 h-8 rounded border border-input bg-card px-3 text-sm text-foreground focus:border-primary disabled:opacity-50"
export const hintClass = "mt-2 text-xs leading-[20px] text-muted-foreground"
export const actionsClass = "flex-row flex-wrap items-center gap-2"

export function FormGrid(p: { children: (width: number) => JSX.Element }) {
  const width = signal(0)
  return <View class="w-full flex-row flex-wrap gap-x-6" onLayout={event => width.set(event.bounds.size.width)}>
    {p.children(width() > 592 ? (width() - 24) / 2 : width())}
  </View>
}
export function FormItem(p: { title?: string; width?: number; side?: JSX.Element; children: JSX.Element }) {
  return <View class="min-w-0 mb-6" style={{ width: p.width ?? "100%" }}>
    <If when={!!p.title}>
      <View class="min-h-6 mb-2 flex-row items-center justify-between gap-2">
        <Text class="min-w-0 flex-1 text-sm font-medium text-foreground">{p.title}</Text>
        {p.side}
      </View>
    </If>
    {p.children}
  </View>
}
export function Hint(p: { text: string }) {
  return <Text class={hintClass}>{p.text}</Text>
}
export function SettingError(p: { text: string; warning?: boolean; children?: JSX.Element }) {
  return <View role="alert" class={(p.warning ? "bg-brew-warning/10" : "bg-destructive/10") + " rounded px-4 py-3 gap-2"}>
    <Text class={"text-sm " + (p.warning ? "text-brew-warning" : "text-destructive")}>{p.text}</Text>
    {p.children}
  </View>
}
export function SettingButton(p: {
  id?: string; label: string; press(): void; disabled?: boolean; kind?: "primary" | "link" | "warning"
}) {
  const appearance = () => {
    if (p.kind === "primary") return "border-primary bg-primary hover:bg-primary/90"
    if (p.kind === "link" || p.kind === "warning") return "px-0 border-transparent"
    return "border-input bg-card hover:bg-accent"
  }
  return <Button testID={p.id} accessibilityLabel={p.label} disabled={p.disabled}
    class={button + " self-start rounded border px-[15px] h-8 " + appearance()}
    onPress={p.press}>
    <Text class={"text-sm " + (p.kind === "primary" ? "text-primary-foreground" :
      p.kind === "link" ? "text-primary" : p.kind === "warning" ? "text-brew-warning" : "text-foreground")}>{p.label}</Text>
  </Button>
}
export function SettingInput(p: {
  id?: string; label: string; value: string; change?(value: string): void
  disabled?: boolean; masked?: boolean; rows?: number; placeholder?: string
}) {
  return <Input testID={p.id} accessibilityLabel={p.label} value={p.value} masked={p.masked}
    disabled={p.disabled} readonly={!p.change} multiline={!!p.rows}
    placeholder={p.placeholder} autoCapitalize="none" autoCorrect={false}
    class={fieldClass}
    style={p.rows ? { height: p.rows * 20 + 12, padding: 8 } : undefined}
    onChange={({ value }) => p.change?.(value)} />
}
export function SettingNumber(p: {
  id?: string; label: string; value?: number; change(value: number | undefined): void
  disabled?: boolean; min?: number; max?: number; integer?: boolean; placeholder?: string; controlsRight?: boolean
}) {
  return <NumberInput testID={p.id} accessibilityLabel={p.label} value={p.value ?? null} min={p.min} max={p.max}
    step={p.integer === false ? 0.1 : 1} disabled={p.disabled} controlsRight={p.controlsRight}
    class="w-full min-w-0 h-8 flex-row items-stretch rounded border border-input bg-card disabled:opacity-50 overflow-hidden"
    inputClass={"flex-1 min-w-0 px-2 text-sm text-foreground" + (p.controlsRight ? "" : " text-center")}
    controlsClass="h-full w-8 shrink-0 flex-col"
    incrementButtonClass={(p.controlsRight ? "flex-1" : "w-[30px] shrink-0 bg-accent/50") +
      " items-center justify-center border-l border-input hover:bg-accent"}
    decrementButtonClass={(p.controlsRight ? "flex-1 border-t border-l" : "w-[30px] shrink-0 border-r bg-accent/50") +
      " items-center justify-center border-input hover:bg-accent"}
    incrementButton={<Text class="text-xs text-muted-foreground">{p.controlsRight ? "⌃" : "+"}</Text>}
    decrementButton={<Text class="text-xs text-muted-foreground">{p.controlsRight ? "⌄" : "−"}</Text>}
    placeholder={p.placeholder}
    onChange={event => p.change(event.value ?? undefined)} />
}
export type Choice = { value: string; title: string; disabled?: boolean }
export function SettingSelect(p: {
  id?: string; label: string; value?: string; items: Choice[]; change(value: string): void
  placeholder?: string; searchable?: boolean; disabled?: boolean; cleanable?: boolean
}) {
  return <Select testID={p.id} accessibilityLabel={p.label} items={p.items}
    value={p.value ?? null} searchable={p.searchable} searchAccessibilityLabel={p.label}
    disabled={p.disabled} cleanable={p.cleanable} cover={false} offset={4}
    onChange={event => p.change(event.value ?? "")}
    class="w-full min-w-0"
    itemClass="rounded px-3 py-2 text-sm text-foreground focus:bg-accent disabled:opacity-40"
    searchClass={fieldClass}
    popupClass="rounded-md border border-border bg-popover p-1 text-popover-foreground"
    trigger={<View class={fieldClass + " flex-row items-center justify-between gap-2"}>
      <Text class={font + " min-w-0 flex-1"} style={{ numberOfLines: 1 }}>
        {p.items.find(item => item.value === p.value)?.title ?? p.placeholder ?? T("defaultValue")}
      </Text>
      <Text class="text-sm text-muted-foreground">⌄</Text>
    </View>} />
}
export function Divider(p: { title: string }) {
  return <View class="flex-row items-center mt-3 mb-6">
    <View class="w-4 border-t border-border" />
    <Text class="px-3 text-sm text-foreground">{p.title}</Text>
    <View class="flex-1 border-t border-border" />
  </View>
}
export function Section(p: { id: string; title: string; opened: boolean; children: JSX.Element }) {
  return <AccordionItem value={p.id} class="border-b border-border">
    <AccordionHeader>
      <AccordionTrigger testID={"llama-settings-" + p.id} accessibilityLabel={p.title}
        class={button + " min-h-[48px] justify-between flex-row items-center"}>
        <Text class="text-sm font-medium text-foreground">{p.title}</Text>
        <Text class="text-base text-muted-foreground">{p.opened ? "⌄" : "›"}</Text>
      </AccordionTrigger>
    </AccordionHeader>
    <AccordionPanel accessibilityLabel={p.title} keepMounted reveal><View class="pb-5">{p.children}</View></AccordionPanel>
  </AccordionItem>
}
