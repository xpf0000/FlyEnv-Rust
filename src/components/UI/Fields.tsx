import { signal, Text, View } from "nsh"
import { Checkbox, Input, Select, Switch, Tab, Tabs } from "nsh/base"
import { faint, font, row } from "./styles"

export function Toggle(p: {
  checked: boolean
  disabled?: boolean
  label: string
  preference?: boolean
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
      trackClass={"h-5 w-10 p-0.5 rounded-full bg-track transition-colors " +
        (p.preference ? "checked:bg-primary" : "checked:bg-success")}
      thumbClass="size-4 rounded-full bg-knob transition-transform checked:translate-x-5"
    />
  )
}
export function Check(p: {
  drawer?: boolean
  compact?: boolean
  checked: boolean
  disabled?: boolean
  label: string
  onChange: (v: boolean) => void
}) {
  return (
    <Checkbox
      checked={p.checked}
      accessibilityLabel={p.label}
      onChange={({ checked }) => p.onChange(checked === true)}
      disabled={p.disabled}
      class={(p.drawer || p.compact ? "flex-row items-center gap-1" : row) + " min-w-0 shrink disabled:opacity-50"}
      indicatorClass={(p.drawer || p.compact ? "size-3.5 rounded-sm" : "size-4 rounded") +
        " border border-input items-center justify-center checked:bg-primary checked:border-primary"}
      indicator={<Text class="text-xs text-primary-foreground">{p.checked ? "✓" : ""}</Text>}
    >
      <Text class={(p.drawer ? "text-base text-foreground" : font) + " min-w-0 shrink"} style={{ numberOfLines: 1 }}>
        {p.label}
      </Text>
    </Checkbox>
  )
}
export interface Choice {
  disabled?: boolean
  value: string
  title: string
}
export function Segments(p: {
  items: Choice[]
  joined?: boolean | "small"
  itemHeight?: number
  onCard?: boolean
  value: string
  onChange: (v: string) => void
  id?: string
}) {
  const small = () => p.joined === "small"
  const segmentEdges = (index: number) => {
    if (!small() || !p.onCard) return ""
    if (p.items.length === 1) return "rounded-[4px] "
    if (index === p.items.length - 1) return "rounded-r-[4px] "
    return (index === 0 ? "rounded-l-[4px] " : "") + "border-r border-input "
  }
  return (
    <Tabs
      testID={p.id}
      class={p.joined
        ? "flex-row flex-wrap shrink rounded overflow-hidden border border-input " +
          (p.onCard ? "self-start bg-card" : "bg-onboarding-card")
        : "self-start flex-row flex-wrap gap-0.5 rounded-lg border border-border bg-muted p-1"}
    >
      <Each of={p.items} key={(item) => item.value}>
        {(item, index) => (
          <Tab
            testID={"tab-" + item().value}
            accessibilityLabel={item().title}
            disabled={item().disabled}
            selected={p.value === item().value}
            onPress={() => p.onChange(item().value)}
            style={p.itemHeight ? { height: p.itemHeight } : undefined}
            class={
              (item().disabled ? "opacity-40 " : "") +
              (small() ? "h-5 px-[11px] " : p.joined ? "h-[30px] border-r border-input px-[15px] " : "h-7 rounded-lg px-3 ") +
              segmentEdges(index()) +
              "justify-center active:opacity-75 focus-visible:ring-2 focus-visible:ring-ring " +
              (p.value === item().value ? "bg-primary hover:bg-primary" : "hover:bg-accent")
            }
          >
            <Text
              class={
                (small() ? "text-xs font-medium " : p.joined ? "text-sm " : "text-xs ") +
                (p.value === item().value ? "text-primary-foreground" : p.joined ? "text-foreground" : "text-muted-foreground")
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
  placeholder?: string
  triggerClass?: string
  success?: boolean
  disabled?: boolean
  fill?: boolean
  drawer?: boolean
  dropdown?: boolean
  items: Choice[]
  value: string
  label: string
  onChange: (v: string) => void
  id?: string
}) {
  const expanded = signal(false)
  return (
    <Select
      testID={p.id}
      value={p.value}
      items={p.items}
      onOpenChange={e => expanded.set(e.open)}
      cover={p.drawer || p.dropdown ? false : undefined}
      offset={p.drawer || p.dropdown ? 12 : undefined}
      accessibilityLabel={p.label}
      onChange={({ value }) => {
        if (value) p.onChange(value)
      }}
      disabled={p.disabled}
      class="disabled:opacity-50"
      popupClass={p.dropdown ? "rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md" :
        "rounded-md border border-border bg-popover p-1 text-popover-foreground"}
      itemClass={p.dropdown ? "h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold" :
        "rounded px-3 py-2 text-sm text-foreground focus:bg-accent"}
      trigger={
        <View
          class={
            (p.fill ? "w-full" : "w-48") +
            " h-8 flex-row items-center justify-between border px-3 " +
            (p.triggerClass ?? ("rounded-md border-input " +
              (p.dropdown ? p.disabled ? "bg-dropdown-focus" : "bg-card" :
                p.drawer && p.disabled ? "bg-form-nav opacity-50" : "bg-card hover:bg-accent")))
          }
        >
          <Text class={(p.dropdown && (p.disabled || expanded() || (!!p.placeholder && !p.value)) ? "text-sm text-disabled" : p.success ? "text-sm text-success" : font) + " min-w-0 shrink"}
            style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
            {p.items.find((i) => i.value === p.value)?.title ?? (p.value || p.placeholder || "")}
          </Text>
          <If when={!!p.dropdown} else={<Text class={faint}>⌄</Text>}>
            <View class={"size-[7px] rotate-45 border-disabled " +
              (expanded() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />
          </If>
        </View>
      }
    />
  )
}
export function Field(p: {
  label?: string
  masked?: boolean
  autoFocus?: boolean
  disabled?: boolean
  value: string
  onChange: (v: string) => void
  placeholder: string
  id?: string
  onSubmit?: () => void
}) {
  return (
    <Input
      testID={p.id}
      masked={p.masked}
      accessibilityLabel={p.label ?? p.placeholder}
      disabled={p.disabled}
      autoFocus={p.autoFocus}
      placeholder={p.placeholder}
      value={p.value}
      onChange={({ value }) => p.onChange(value)}
      onSubmit={p.onSubmit}
      class="h-8 min-w-20 flex-1 rounded-md border border-input bg-card px-2 text-sm text-foreground placeholder:text-muted-foreground focus:border-primary disabled:opacity-50"
    />
  )
}
