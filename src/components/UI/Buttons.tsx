import { Image, Text } from "nsh"
import { Button, Tooltip } from "nsh/base"
import { icon } from "./icons"
import { button } from "./styles"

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
