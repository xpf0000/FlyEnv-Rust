import { Image, Text, View, type JSX } from "nsh"
import { AlertDialog, Button, Checkbox, Input, Select, Switch, Tab, Tabs, Tooltip } from "nsh/base"
import { icon } from "./icons"
import { t } from "./i18n"

export const row = "flex-row items-center gap-2"
export const font = "text-sm text-foreground"
export const faint = "text-xs text-muted-foreground"
export const outline = "rounded-md border border-border bg-card"
export const panel =
  "flex-1 min-h-0 min-w-0 overflow-hidden rounded-md border border-border bg-card"
export const button =
  "rounded-md justify-center items-center hover:bg-accent active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40"
export const footer = "flex-row flex-wrap items-center gap-2 px-3 py-2 border-t border-border"
// FlyEnv's default editorConfig uses a 16 pt code face at double line height.
export const editorLook = {
  fontSize: 16,
  lineHeight: 32,
  fontFamily: "monospace",
  class: "flex-1 min-h-0 bg-editor",
  classes: {
    gutter: "bg-editor",
    content: "bg-editor",
    selection: "bg-primary/35",
    activeLine: "bg-muted/35",
  },
}
export function Tip(p: { text: string }) {
  return (
    <Tooltip placement="bottom" class="rounded-md border border-border bg-popover px-2 py-1">
      <Text class="text-xs text-popover-foreground">{p.text}</Text>
    </Tooltip>
  )
}
export function Glyph(p: { name: string; size?: number; active?: boolean }) {
  return (
    <Image
      src={icon(p.name)}
      style={{ width: p.size ?? 18, height: p.size ?? 18 }}
      class={p.active ? "tint-primary" : "tint-foreground"}
    />
  )
}
export function IconButton(p: {
  name: string
  label: string
  onPress: () => void
  disabled?: boolean
  id?: string
}) {
  return (
    <Button
      testID={p.id}
      accessibilityLabel={p.label}
      tooltip={<Tip text={p.label} />}
      onPress={p.onPress}
      disabled={p.disabled}
      class={button + " size-8"}
    >
      <Glyph name={p.name} />
    </Button>
  )
}
export function Action(p: {
  label: string
  onPress: () => void
  disabled?: boolean
  primary?: boolean
  id?: string
}) {
  return (
    <Button
      testID={p.id}
      accessibilityLabel={p.label}
      onPress={p.onPress}
      disabled={p.disabled}
      class={
        button +
        " px-3 h-8 border " +
        (p.primary ? "border-primary bg-primary hover:bg-primary-hover" : "border-border bg-card")
      }
    >
      <Text class={p.primary ? "text-xs text-primary-foreground" : "text-xs text-foreground"}>
        {p.label}
      </Text>
    </Button>
  )
}
export function Toggle(p: {
  checked: boolean
  disabled?: boolean
  label: string
  onChange: () => void
  id?: string
}) {
  return (
    <Switch
      testID={p.id}
      accessibilityLabel={p.label}
      checked={p.checked}
      disabled={p.disabled}
      onChange={p.onChange}
      class="justify-center disabled:opacity-50"
      trackClass="h-5 w-10 p-0.5 rounded-full bg-track transition-colors checked:bg-success"
      thumbClass="size-4 rounded-full bg-knob transition-transform checked:translate-x-5"
    />
  )
}
export function Check(p: { checked: boolean; label: string; onChange: (v: boolean) => void }) {
  return (
    <Checkbox
      checked={p.checked}
      accessibilityLabel={p.label}
      onChange={({ checked }) => p.onChange(checked === true)}
      class={row}
      indicatorClass="size-4 rounded border border-input items-center justify-center checked:bg-primary checked:border-primary"
      indicator={<Text class="text-xs text-primary-foreground">{p.checked ? "✓" : ""}</Text>}
    >
      <Text class={font}>{p.label}</Text>
    </Checkbox>
  )
}
export interface Choice {
  value: string
  title: string
}
export function Segments(p: {
  items: Choice[]
  value: string
  onChange: (v: string) => void
  id?: string
}) {
  return (
    <Tabs
      testID={p.id}
      class="self-start flex-row flex-wrap gap-0.5 rounded-lg border border-border bg-muted p-1"
    >
      <Each of={p.items} key={(item) => item.value}>
        {(item) => (
          <Tab
            testID={"tab-" + item().value}
            accessibilityLabel={item().title}
            selected={p.value === item().value}
            onPress={() => p.onChange(item().value)}
            class={
              "h-7 justify-center rounded-lg px-3 active:opacity-75 focus-visible:ring-2 focus-visible:ring-ring " +
              (p.value === item().value ? "bg-primary hover:bg-primary" : "hover:bg-accent")
            }
          >
            <Text
              class={
                p.value === item().value
                  ? "text-xs text-primary-foreground"
                  : "text-xs text-muted-foreground"
              }
            >
              {item().title}
            </Text>
          </Tab>
        )}
      </Each>
    </Tabs>
  )
}
export function ChoiceField(p: {
  items: Choice[]
  value: string
  label: string
  onChange: (v: string) => void
  id?: string
}) {
  return (
    <Select
      testID={p.id}
      value={p.value}
      items={p.items}
      accessibilityLabel={p.label}
      onChange={({ value }) => {
        if (value) p.onChange(value)
      }}
      popupClass="rounded-md border border-border bg-popover p-1 text-popover-foreground"
      itemClass="rounded px-3 py-2 text-sm text-foreground focus:bg-accent"
      trigger={
        <View class="h-8 w-48 flex-row items-center justify-between rounded-md border border-input bg-card px-3 hover:bg-accent">
          <Text class={font}>{p.items.find((i) => i.value === p.value)?.title ?? p.value}</Text>
          <Text class={faint}>⌄</Text>
        </View>
      }
    />
  )
}
export function Field(p: {
  value: string
  onChange: (v: string) => void
  placeholder: string
  id?: string
  onSubmit?: () => void
}) {
  return (
    <Input
      testID={p.id}
      accessibilityLabel={p.placeholder}
      placeholder={p.placeholder}
      value={p.value}
      onChange={({ value }) => p.onChange(value)}
      onSubmit={p.onSubmit}
      class="h-8 min-w-20 flex-1 rounded-md border border-input bg-card px-2 text-sm text-foreground placeholder:text-muted-foreground focus:border-primary"
    />
  )
}
export function Header(p: { label?: string; children?: JSX.Element; right?: JSX.Element }) {
  return (
    <View class="min-h-[58px] flex-row items-center justify-between gap-2 border-b border-border px-3 py-2">
      <View class={row + " min-w-0 flex-1"}>
        <If when={p.label}>
          <Text class={font + " font-medium"}>{p.label}</Text>
        </If>
        {p.children}
      </View>
      {p.right}
    </View>
  )
}
export function Empty(p: { label: string; action?: JSX.Element }) {
  return (
    <View class="min-h-24 items-center justify-center gap-3 p-4">
      <Text class={faint}>{p.label}</Text>
      {p.action}
    </View>
  )
}
export function Badge(p: { label: string; ok?: boolean }) {
  return (
    <View class="self-start flex-row items-center gap-1.5">
      <View class={(p.ok ? "bg-success" : "bg-disabled") + " size-2 rounded-full"} />
      <Text class={faint}>{p.label}</Text>
    </View>
  )
}
export async function confirm(title: string, description: string) {
  const result = await AlertDialog.show({
    title,
    description,
    actions: [
      { id: "cancel", label: t("cancel"), role: "cancel" },
      { id: "accept", label: t("confirm"), role: "default" },
    ],
  })
  return result.action === "accept"
}
