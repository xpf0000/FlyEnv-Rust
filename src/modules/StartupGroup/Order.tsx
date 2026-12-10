import { Image, Text, View, type Bounds, type PanEvent } from "nsh"
import { Button, Menu, MenuItem } from "nsh/base"
import { button, font, Tip } from "../../components/UI/index"
import handle from "./handle.svg"
import { groupText } from "./lang"

export function moved<T>(items: readonly T[], from: number, to: number): T[] {
  const result = [...items]
  if (from < 0 || to < 0 || from >= items.length || to >= items.length || from === to) return result
  result.splice(to, 0, result.splice(from, 1)[0]!)
  return result
}

export class OrderPositions {
  readonly frames = new Map<string, Bounds>()

  destination(ids: string[], from: number, event: PanEvent) {
    const frame = this.frames.get(ids[from]!)
    if (!frame || event.cancelled) return from
    const x = frame.origin.x + frame.size.width / 2 + event.translation.x
    const y = frame.origin.y + frame.size.height / 2 + event.translation.y
    return ids.findIndex((id) => {
      const b = this.frames.get(id)
      return (
        b &&
        x >= b.origin.x &&
        x <= b.origin.x + b.size.width &&
        y >= b.origin.y &&
        y <= b.origin.y + b.size.height
      )
    })
  }
}

export function OrderHandle(p: {
  id: string
  label: string
  index: number
  count: number
  disabled: boolean
  drop: (event: PanEvent) => void
  move: (to: number) => void
}) {
  const label = () => groupText("order") + " · " + p.label
  const option = (key: string, delta: number, disabled: boolean) => (
    <MenuItem
      testID={p.id + "-" + key}
      disabled={disabled}
      onSelect={() => {
        if (!p.disabled) p.move(p.index + delta)
      }}
      class="rounded px-3 py-2 hover:bg-accent focus:bg-accent disabled:opacity-40"
    >
      <Text class={font}>{groupText(key)}</Text>
    </MenuItem>
  )
  return (
    <View
      onPanEnd={(e) => {
        if (!p.disabled) p.drop(e)
      }}
    >
      <Menu
        popupClass="rounded-md border border-border bg-popover p-1"
        trigger={
          <Button
            testID={p.id}
            accessibilityLabel={label()}
            disabled={p.disabled}
            class={button + " size-8"}
            tooltip={<Tip text={label()} />}
          >
            <Image src={handle} class="size-5 tint-muted-foreground" />
          </Button>
        }
      >
        {option("earlier", -1, p.index <= 0)}
        {option("later", 1, p.index >= p.count - 1)}
      </Menu>
    </View>
  )
}
