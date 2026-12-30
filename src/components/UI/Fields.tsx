import tokens from "../../theme/tokens.json"
import { colorScheme, signal, Text, View, type ViewRef } from "nsh"
import { Checkbox, Input, Select, Switch, Tab, Tabs } from "nsh/base"
import { CardAppearance } from "./ModuleCard"
import { faint, font, row } from "./styles"

export function Toggle(p: {
  checked: boolean
  disabled?: boolean
  label: string
  preference?: boolean
  elementPlus?: boolean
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
      class={p.elementPlus ? "h-8 justify-center disabled:opacity-60" : "justify-center disabled:opacity-50"}
      trackClass={"h-5 w-10 p-0.5 rounded-full " +
        (p.elementPlus ? "bg-form-border " : "bg-track ") + "transition-colors " +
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
  elevated?: boolean
  value: string
  onChange: (v: string) => void
  id?: string
}) {
  const segmented = p.elevated && !p.joined && CardAppearance().segmented
  const radio = p.joined === true && p.onCard && CardAppearance().segmented
  const line = radio ? "border-form-border " : "border-input "
  const small = () => p.joined === "small"
  const segmentEdges = (index: number) => {
    if ((!small() && !radio) || !p.onCard) return ""
    if (p.items.length === 1) return "rounded-[4px] "
    if (index === p.items.length - 1) return "rounded-r-[4px] "
    return (index === 0 ? "rounded-l-[4px] " : "") + "border-r " + line
  }
  return (
    <Tabs
      testID={p.id}
      style={p.elevated && colorScheme() === "light" ?
        { boxShadow: [{ x: 0, y: 2, blur: 8, color: tokens.cssVars.light["segment-shadow"] }] } : undefined}
      class={p.joined
        ? "flex-row flex-wrap shrink rounded overflow-hidden border " + line +
          (p.onCard ? "self-start bg-card" : "bg-onboarding-card")
        : "self-start flex-row flex-wrap gap-0.5 rounded-lg border bg-muted p-1 " + (segmented ? "border-module-tabs-line" : "border-border")}
    >
      <Each of={p.items} key={(item) => item.value}>
        {(item, index) => (
          <Tab
            testID={"tab-" + item().value}
            activeStyle={segmented ? { transform: [{ scale: 0.98 }] } : undefined}
            focusVisibleStyle={segmented ? { outlineWidth: 2, outlineOffset: 1,
              outlineColor: tokens.cssVars[colorScheme()].primary } : undefined}
            accessibilityLabel={item().title}
            disabled={item().disabled}
            selected={p.value === item().value}
            onPress={() => p.onChange(item().value)}
            style={p.elevated && p.value === item().value && colorScheme() === "light" ?
              { boxShadow: [{ x: 0, y: 2, blur: 6, color: tokens.cssVars.light["segment-active-shadow"] }] }
              : p.itemHeight ? { height: p.itemHeight } : undefined}
            class={
              (item().disabled ? (segmented ? "opacity-45 " : "opacity-40 ") : "") +
              (small() ? "h-5 px-[11px] " : radio ? "h-[30px] px-[14.5px] "
                : p.joined ? "h-[30px] border-r border-input px-[15px] " : "h-7 rounded-lg px-3 ") +
              segmentEdges(index()) +
              "justify-center " +
              (segmented
                // Track hover on the active tab too, so moving away while
                // selected clears the state before this tab becomes inactive.
                ? item().disabled ? "" : p.value === item().value ? "bg-primary hover:bg-primary"
                  : "opacity-60 hover:opacity-90 hover:bg-helper-button-hover"
                : "active:opacity-75 focus-visible:ring-2 focus-visible:ring-ring " +
                  (p.value === item().value ? "bg-primary hover:bg-primary" : "hover:bg-accent"))
            }
          >
            <Text
              class={
                (small() ? "text-xs font-medium " : radio ? "text-sm font-medium " : p.joined ? "text-sm " : "text-xs ") +
                (segmented && item().disabled ? "text-disabled" : p.value === item().value ? "text-primary-foreground"
                  : radio ? "text-dialog-foreground" : p.joined ? "text-foreground" : segmented ? "text-helper-heading" : "text-muted-foreground")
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
  paddingClass?: string
  textClass?: string
  success?: boolean
  disabled?: boolean
  fill?: boolean
  drawer?: boolean
  dropdown?: boolean
  menuSize?: { width: number; maxListHeight: number; letterSpacing: number }
  items: Choice[]
  value: string
  label: string
  onChange: (v: string) => void
  id?: string
}) {
  const expanded = signal(false)
  const menuAbove = signal<boolean | undefined>(undefined)
  let trigger: ViewRef | undefined
  let positionRow: ViewRef | undefined
  // The saved language can remain valid after its display label is removed.
  // Position an unselected popup from its first row without selecting it.
  const referenceRow = (value: string, index: number) =>
    value === p.value || (index === 0 && !p.items.some(choice => choice.value === p.value))
  async function placeArrow() {
    // A native popup can flip when the form is scrolled near the bottom.
    const [anchor, row] = await Promise.all([trigger?.measure(), positionRow?.measure()])
    if (anchor && row && expanded()) menuAbove.set(row.pagePosition.y < anchor.pagePosition.y)
  }
  return (
    <Select
      testID={p.id}
      value={p.value}
      items={p.items}
      onOpenChange={e => {
        expanded.set(e.open)
        if (!e.open) {
          positionRow = undefined
          menuAbove.set(undefined)
        }
      }}
      onOpen={p.menuSize ? () => void placeArrow() : undefined}
      cover={p.drawer || p.dropdown ? false : undefined}
      offset={p.drawer || p.dropdown ? 12 : undefined}
      accessibilityLabel={p.label}
      onChange={({ value }) => {
        if (value) p.onChange(value)
      }}
      disabled={p.disabled}
      class="disabled:opacity-50"
      popupStyle={p.menuSize ? { width: p.menuSize.width, boxShadow: [
        { x: 0, y: colorScheme() === "light" ? 2 : 0, blur: 12, color: tokens.cssVars[colorScheme()]["site-shadow"] },
      ] } : undefined}
      listStyle={p.menuSize ? { maxHeight: p.menuSize.maxListHeight, paddingVertical: 6 } : undefined}
      renderItem={p.menuSize ? item => <Text testID={p.id + "-option-" + item.index}
        ref={view => { if (referenceRow(item.value, item.index)) positionRow = view }}
        onLayout={() => {
          // A virtualized selection can mount after the popup itself.
          if (referenceRow(item.value, item.index) && menuAbove() === undefined && expanded()) void placeArrow()
        }}
        style={{ numberOfLines: 1, textOverflow: "ellipsis", letterSpacing: p.menuSize?.letterSpacing }}>{item.title}</Text> : undefined}
      popupClass={p.dropdown ? "rounded border border-border bg-popover dark:bg-editor shadow-md" + (p.menuSize ? "" : " py-[6px]") :
        "rounded-md border border-border bg-popover p-1 text-popover-foreground"}
      itemClass={p.dropdown ? "h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold" :
        "rounded px-3 py-2 text-sm text-foreground focus:bg-accent"}
      trigger={
        <View
          ref={view => { trigger = view }}
          class={
            (p.fill ? "w-full" : "w-48") +
            " h-8 flex-row items-center justify-between border " + (p.paddingClass ?? "px-3") + " " +
            (p.triggerClass ?? ("rounded-md border-input " +
              (p.dropdown ? p.disabled ? "bg-dropdown-focus" : "bg-card" :
                p.drawer && p.disabled ? "bg-form-nav opacity-50" : "bg-card hover:bg-accent")))
          }
        >
          <Text class={(p.dropdown && (p.disabled || expanded() || (!!p.placeholder && !p.value)) ? "text-sm text-disabled" : p.success ? "text-sm text-success" : (p.textClass ?? font)) + " min-w-0 shrink"}
            style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
            {p.items.find((i) => i.value === p.value)?.title ?? (p.value || p.placeholder || "")}
          </Text>
          <If when={!!p.dropdown} else={<Text class={faint}>⌄</Text>}>
            <View class={"size-[7px] rotate-45 border-disabled " +
              (expanded() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />
          </If>
          <If when={!!p.menuSize && menuAbove() !== undefined}>
            <View testID={p.id + "-menu-arrow"}
              class={"absolute pointer-events-none left-1/2 -ml-[5px] size-2.5 rotate-45 rounded-[1px] bg-popover dark:bg-editor border-border " +
                (menuAbove() ? "-top-[18px] border-b border-r" : "-bottom-[18px] border-t border-l")} />
          </If>
        </View>
      }
    />
  )
}
export function Field(p: {
  label?: string
  inputClass?: string
  onBlur?: () => void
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
      onBlur={p.onBlur}
      onSubmit={p.onSubmit}
      class={"h-8 min-w-20 flex-1 border border-input bg-card text-sm text-foreground placeholder:text-muted-foreground focus:border-primary " +
        (p.inputClass ?? "rounded-md px-2 disabled:opacity-50")}
    />
  )
}
