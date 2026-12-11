import { Image, Scroll, Text, View, type Bounds } from "nsh"
import { displays, Window } from "nsh/desktop"
import { Button } from "nsh/base"
import { Glyph, Toggle } from "../components/UI/index"
import { icon } from "../components/UI/icons"
import { t } from "../lang"
import { trayPlacement } from "./trayPlacement"

export interface TrayEntry {
  id: string
  label: string
  icon?: string
  color?: string
  checked?: boolean
  disabled?: boolean
  onSelect(): void
}

interface Contents {
  power: () => TrayEntry | undefined
  groups: () => TrayEntry[]
  services: () => TrayEntry[]
  commands: () => TrayEntry[]
}

function Control(p: { item: TrayEntry }) {
  return (
    <View class="h-[45px] flex-row items-center gap-3 px-[18px] hover:bg-accent">
      <View class="size-[30px] shrink-0 items-center justify-center">
        <If when={!!p.item.icon} else={<View class="size-2.5 rounded-full" style={{ backgroundColor: p.item.color || "#409eff" }} />}>
          <Image src={icon(p.item.icon ?? "")} class={p.item.checked ? "size-[30px]" : "size-[30px] opacity-60"} />
        </If>
      </View>
      <Text class="min-w-0 flex-1 text-sm text-foreground" style={{ numberOfLines: 1 }}>{p.item.label}</Text>
      <Toggle id={"tray-" + p.item.id} label={p.item.label} checked={p.item.checked ?? false}
        disabled={p.item.disabled} onChange={p.item.onSelect} />
    </View>
  )
}

export function TrayPanel(p: Contents & { placement: NonNullable<ReturnType<typeof trayPlacement>> }) {
  const direction = p.placement.arrow
  const offset = p.placement.offset - 6
  const inset = direction === "top" ? { paddingTop: 7 } : direction === "bottom" ? { paddingBottom: 7 }
    : direction === "left" ? { paddingLeft: 7 } : { paddingRight: 7 }
  const arrow = direction === "top" || direction === "bottom"
    ? { [direction]: 3, left: offset }
    : { [direction]: 3, top: offset }
  return (
    <View testID="tray-panel" class="flex-1" style={inset}>
      <View class="absolute size-3 rotate-45 rounded-sm bg-sidebar" style={arrow} />
      <View class="flex-1 overflow-hidden rounded-[10px] bg-sidebar">
        <If when={p.power() !== undefined}>
          <View class="h-[60px] shrink-0 flex-row items-center justify-end px-5">
            <Button testID="tray-power" accessibilityLabel={p.power()?.label ?? t("groupTitle")}
              disabled={p.power()?.disabled} selected={p.power()?.checked}
              class="size-9 items-center justify-center rounded hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
              onPress={() => p.power()?.onSelect()}>
              <Glyph name="switch" size={24} active={p.power()?.checked} />
            </Button>
          </View>
        </If>
        <Scroll class="min-h-0 flex-1" horizontal={false}>
          <View>
            <Each of={p.groups()} key={item => item.id}>{item => <Control item={item()} />}</Each>
            <If when={p.groups().length > 0 && p.services().length > 0}>
              <View class="mx-[18px] my-1 h-px bg-border" />
            </If>
            <Each of={p.services()} key={item => item.id}>{item => <Control item={item()} />}</Each>
          </View>
        </Scroll>
        <View class="h-[60px] shrink-0 flex-row items-center justify-between px-6">
          <Each of={p.commands()} key={item => item.id}>
            {item => <Button testID={"tray-" + item().id} onPress={() => item().onSelect()}
              class="h-8 items-center justify-center rounded px-1 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring">
              <Text class="text-sm text-foreground">{item().label}</Text>
            </Button>}
          </Each>
        </View>
      </View>
    </View>
  )
}

export function openTrayPanel(bounds: Bounds, content: Contents) {
  const previous = Window.get("tray")
  if (previous) {
    previous.close()
    return
  }
  const placement = trayPlacement(bounds, displays())
  if (!placement) return
  Window.open(() => <TrayPanel {...content} placement={placement} />, {
    id: "tray",
    title: "FlyEnv",
    kind: "popup",
    activate: true,
    focusable: true,
    closeOnBlur: true,
    closeOnEscape: true,
    defaultPosition: placement.position,
    defaultSize: placement.size,
    display: placement.display,
    taskbar: false,
    workspaces: "all",
    transparent: true,
  })
}
