import { Text, View, type JSX } from "nsh"
import { Button, Input, Switch, Tab, Tabs } from "nsh/base"
import { t } from "../../lang"
import { Glyph } from "../UI"

export const label = (name: string) => t("languageProjects." + name)
export const outlined = "h-8 flex-row items-center justify-center gap-1 rounded border border-form-border bg-dialog px-[15px] hover:bg-accent disabled:opacity-50"
const heading = "text-[15px] font-semibold text-foreground dark:text-form-line"

export function Block(p: { title: string; first?: boolean; action?: JSX.Element; children: JSX.Element }) {
  return (
    <View>
      <View class={"flex-row items-center justify-between px-[10px] " +
        (p.first ? "h-[50.5px] pb-4" : "h-[66.5px]")}>
        <Text class={heading}>{p.title}</Text>
        {p.action}
      </View>
      <View class="rounded-lg bg-form-panel p-5">{p.children}</View>
    </View>
  )
}

export function FormInput(p: {
  composition: (value: boolean) => void
  id: string
  value: string
  change: (v: string) => void
  placeholder: string
  accessibilityLabel?: string
  disabled: boolean
  error?: boolean
  onBlur?: () => void
  multiline?: boolean
  small?: boolean
  numeric?: boolean
  compactWidth?: boolean
}) {
  return (
    <Input
      testID={p.id}
      value={p.value}
      onChange={({ value }) => p.change(value)}
      accessibilityLabel={p.accessibilityLabel ?? p.placeholder}
      placeholder={p.placeholder}
      disabled={p.disabled}
      onCompositionChange={({ composing }) => p.composition(composing)}
      onBlur={() => { p.composition(false); p.onBlur?.() }}
      autoCorrect={false}
      autoCapitalize="none"
      multiline={p.multiline}
      keyboardType={p.numeric ? "numeric" : undefined}
      class={(p.compactWidth ? "w-[156px] text-sm " : "text-base ") + "text-foreground dark:text-white placeholder:text-muted-foreground dark:placeholder:text-form-line disabled:opacity-50 " +
        (p.multiline ? "h-[120px] rounded-lg p-[10px] " : p.small ? "h-8 " : "h-[42px] ") +
        (p.error
          ? (p.multiline ? "border-2 " : "border-b-2 ") + "border-form-error"
          : (p.multiline ? "border hover:border-2 focus:border-2 " : "border-b hover:border-b-2 focus:border-b-2 ") +
            "border-form-line focus:border-success")}
    />
  )
}

export function Browse(p: { id: string; disabled: boolean; choose: () => void; directory?: boolean }) {
  return (
    <Button testID={p.id} accessibilityLabel={label(p.directory ? "choose" : "chooseFile")}
      class="ml-[30px] size-[18px] justify-center items-center disabled:opacity-50"
      onPress={p.choose} disabled={p.disabled}>
      <Glyph name="folder" success size={18} />
    </Button>
  )
}

export function CheckLine(p: { standalone?: boolean; id: string; title: string; value: boolean; disabled: boolean; change: () => void }) {
  return (
    <View class={"h-8 flex-row items-center justify-between" + (p.standalone ? "" : " mt-4")}>
      <Text class={heading}>{p.title}</Text>
      <Switch testID={p.id} accessibilityLabel={p.title} checked={p.value} disabled={p.disabled} onChange={p.change}
        class="justify-center disabled:opacity-50"
        trackClass="h-5 w-10 p-0.5 rounded-full bg-form-switch-off transition-colors checked:bg-primary"
        thumbClass="size-4 rounded-full bg-knob transition-transform checked:translate-x-5" />
    </View>
  )
}

export function Mode(p: {
  id: string
  compact?: boolean
  items: string[]
  value: string
  disabled: boolean
  change: (value: string) => void
}) {
  return (
    <Tabs class="self-start flex-row rounded overflow-hidden border border-form-border bg-dialog">
      <Each of={p.items} key={(key) => key}>
        {(item) => (
          <Tab testID={p.id + "-" + item()} accessibilityLabel={label(!p.compact && item() === "file" ? "envFile" : item())} selected={item() === p.value}
            disabled={p.disabled} onPress={() => p.change(item())}
            class={"justify-center border-r border-form-border " + (p.compact ? "h-5 px-[11px] " : "h-7 px-[15px] ") +
              (item() === p.value ? "bg-primary" : "hover:bg-accent")}>
            <Text class={"font-medium " + (p.compact ? "text-xs " : "text-sm ") +
              (item() === p.value ? "text-primary-foreground" : "text-foreground")}>
              {label(!p.compact && item() === "file" ? "envFile" : item())}
            </Text>
          </Tab>
        )}
      </Each>
    </Tabs>
  )
}
