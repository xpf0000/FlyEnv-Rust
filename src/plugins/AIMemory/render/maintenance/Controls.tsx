import { Image, reduceMotion, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { MemoryT as T } from "../lang"
import ArrowDown from "./icons/ArrowDown.svg"
import CircleCheck from "./icons/CircleCheck.svg"
import ArrowRight from "../../../../../assets/icons/element-plus/ArrowRight.svg"
import Loading from "../../../../../assets/icons/element-plus/Loading.svg"
import Warning from "../../../../../assets/icons/element-plus/Warning.svg"

export const small = "text-xs leading-[19.2px] text-memory-muted"
export const regular = "text-sm leading-[22.4px] "
export const heading = "text-base leading-[25.6px] font-medium text-memory-text"
const spin = () => reduceMotion() ? "" : " animate-spin"

export function Action(p: {
  id: string; label: string; aria?: string; icon?: typeof Loading; disabled?: boolean
  loading?: boolean; rotating?: boolean; primary?: boolean; large?: boolean; press(): void
}) {
  return <Button testID={"memory-" + p.id} accessibilityLabel={p.aria || p.label}
    disabled={p.disabled} onPress={p.press}
    class={"flex-row items-center justify-center gap-2 border rounded-[7px] max-w-full shrink-0 focus-visible:outline " +
      (p.large ? "min-h-[38px] px-[15px] py-2 " : "min-h-[34px] px-[11px] py-1.5 ") +
      (p.primary ? "bg-memory-gold border-memory-gold hover:opacity-90" :
        "border-memory-stroke/20 bg-memory-soft/2 hover:border-memory-gold/50 hover:bg-memory-gold/5") +
      (p.disabled ? " opacity-50" : "")}>
    <If when={p.icon || p.loading}>
      <Image src={p.loading ? Loading : p.icon!} class={"size-[18px] shrink-0 " +
        (p.primary ? "tint-memory-on-gold" : "tint-memory-text") + (p.loading || p.rotating ? spin() : "")} />
    </If>
    <Text class={regular + (p.primary ? "font-medium text-memory-on-gold" : "text-memory-text")}>{p.label}</Text>
  </Button>
}

export function StateIcon(p: { busy: boolean; healthy: boolean }) {
  return <Image src={p.busy ? Loading : p.healthy ? CircleCheck : Warning}
    class={"size-5 shrink-0 " + (p.healthy ? "tint-memory-healthy" : "tint-memory-gold") + (p.busy ? spin() : "")} />
}

export function Disclosure(p: { id: string; open: boolean; toggle(): void }) {
  return <Button testID={"memory-" + p.id} accessibilityLabel={T("technicalDetails")}
    accessibilityState={{ expanded: p.open }} class="self-start flex-row items-center gap-1 focus-visible:outline" onPress={p.toggle}>
    <Image src={p.open ? ArrowDown : ArrowRight} class="size-3 tint-memory-muted" />
    <Text class={small}>{T("technicalDetails")}</Text>
  </Button>
}

export function Warnings(p: { id: string; warnings: string[] }) {
  const open = signal(false)
  return <If when={p.warnings.length > 0}>
    <View class="mt-2">
      <Disclosure id={p.id} open={open()} toggle={() => open.set(!open())} />
      <If when={open()}>
        <Text class={small}>{p.warnings.map(T).join("\n")}</Text>
      </If>
    </View>
  </If>
}
