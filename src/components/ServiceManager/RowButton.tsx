import { Image, reduceMotion } from "nsh"
import { Button } from "nsh/base"
import { Tip } from "../UI/index"
import { icon } from "../UI/icons"

export function RowButton(p: {
  id?: string
  name: "play" | "stop2" | "icon_refresh" | "more1" | "Loading"
  label: string
  size?: number
  compact?: boolean
  onPress?: () => void
  revealOnHover?: boolean
  disabled?: boolean
  spinning?: boolean
}) {
  return (
    <Button
      testID={p.id}
      accessibilityLabel={p.label}
      tooltip={<Tip text={p.label} />}
      disabled={p.disabled}
      busy={p.spinning}
      onPress={p.onPress}
      class={
        (p.compact ? "size-7" : "size-8") +
        " group items-center justify-center rounded active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring" +
        (p.revealOnHover
          ? " opacity-0 group-hover/installed:opacity-100 focus-visible:opacity-100 transition-opacity"
          : "")
      }
    >
      <Image
        src={icon(p.name)}
        style={{ width: p.size ?? 22, height: p.size ?? 22 }}
        class={
          p.spinning
            ? "tint-muted-foreground" + (reduceMotion() ? "" : " animate-spin")
            : p.disabled
              ? "tint-disabled"
              : p.name === "stop2"
                ? "tint-success"
                : "tint-foreground group-hover:tint-warning"
        }
      />
    </Button>
  )
}
