import { Text, View, type JSX } from "nsh"
import { CardAppearance } from "./ModuleCard"
import { faint, row } from "./styles"

export function Header(p: { spacious?: boolean; minHeight?: number; label?: string; children?: JSX.Element; right?: JSX.Element }) {
  return (
    <View class={(p.spacious ? "min-h-[64px]" : "min-h-[58px]") + " flex-row items-center justify-between gap-2 border-b px-3 py-2 " + CardAppearance().divider}
      style={p.minHeight === undefined ? undefined : { minHeight: p.minHeight }}>
      <View class={row + " min-w-0 flex-1"}>
        <If when={p.label}>
          <Text class={CardAppearance().title + " font-medium"}>{p.label}</Text>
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
