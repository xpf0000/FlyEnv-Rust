import { Text, View, type JSX } from "nsh"
import { faint, font, row } from "./styles"

export function Header(p: { spacious?: boolean; label?: string; children?: JSX.Element; right?: JSX.Element }) {
  return (
    <View class={(p.spacious ? "min-h-[64px]" : "min-h-[58px]") + " flex-row items-center justify-between gap-2 border-b border-border px-3 py-2"}>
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
