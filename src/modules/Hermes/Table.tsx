import { colorScheme, Image, Scroll, signal, type JSX, Text, View } from "nsh"
import { Button, Input } from "nsh/base"
import { Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { label } from "./lang"
import light from "../../../assets/icons/mkcert-empty-light.svg"
import dark from "../../../assets/icons/mkcert-empty-dark.svg"

export const rowStyle = "flex-row h-[49px] shrink-0 items-center border-b border-border/60"
export function Cell(p: { text: string; width: string; head?: boolean; center?: boolean; press?: () => void }) {
  const text = () => <Text class={"text-sm truncate " + (p.head ? "font-semibold text-muted-foreground" :
    "text-dialog-foreground" + (p.press ? " group-hover:text-yellow-500" : ""))}>{p.text}</Text>
  return <View class={"px-3 min-w-0 justify-center " + p.width + (p.center ? " items-center" : "")}
    tooltip={p.text ? <Tip text={p.text} /> : undefined}>
    <If when={!!p.press} else={text()}>
      <Button class="self-start max-w-full group" onPress={() => p.press?.()}>{text()}</Button>
    </If>
  </View>
}
export function Search(p: { id: string; placeholder: string; value: string; change(v: string): void; submit?(): void; small?: boolean }) {
  return <View class={"group flex-row items-center border border-form-border bg-card rounded px-2 " + (p.small ? "h-6" : "h-8")}>
    <Input testID={p.id} value={p.value} placeholder={p.placeholder} accessibilityLabel={p.placeholder}
      class={"flex-1 h-full text-foreground placeholder:text-disabled " + (p.small ? "text-xs" : "text-sm")}
      onChange={e => p.change(e.value)} onSubmit={() => p.submit?.()} autoCorrect={false} autoCapitalize="none" />
    <If when={!!p.value}>
      <Button testID={p.id + "-clear"} class="size-4 opacity-0 group-hover:opacity-100 focus-visible:opacity-100" onPress={() => p.change("")}>
        <Image src={icon("close")} class="size-4 tint-muted-foreground" />
      </Button>
    </If>
  </View>
}
export function NoRows(p: { illustration?: boolean }) {
  return <View class="items-center">
    <View class="h-[60px] justify-center"><Text class="text-sm text-muted-foreground">{label("empty")}</Text></View>
    <If when={p.illustration}>
      <View class="py-10 items-center gap-5">
        <Image src={colorScheme() === "dark" ? dark : light} class="w-40 h-[174px]" />
        <Text class="text-sm text-muted-foreground">{label("empty")}</Text>
      </View>
    </If>
  </View>
}
export function Loading() {
  return <View class="absolute inset-0 justify-center items-center bg-card/80" accessibilityState={{ busy: true }}>
    <Image src={icon("Loading")} class="size-10 tint-primary animate-spin" />
  </View>
}

export function TableViewport(p: { min: number; children?: JSX.Element }) {
  const width = signal(0)
  return <Scroll horizontal bounces={false} class="flex-1 min-h-0"
    onLayout={({ bounds }) => width.set(bounds.size.width)}>
    <View class="h-full" style={{ width: Math.max(p.min, width()) }}>{p.children}</View>
  </Scroll>
}
