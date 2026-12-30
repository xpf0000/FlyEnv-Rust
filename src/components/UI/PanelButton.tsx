import { Image, reduceMotion, type JSX } from "nsh"
import { Button } from "nsh/base"
import { icon } from "./icons"
import { button } from "./styles"

/** The service header reserves one fixed slot, including while a panel opens. */
export function PanelButton(p: {
  id: string
  label: string
  class?: string
  tooltip?: JSX.Element
  opening?: boolean
  openingIcon?: string
  failed?: boolean
  disabled?: boolean
  onPress(): void
}) {
  return (
    <Button testID={p.id} accessibilityLabel={p.label} tooltip={p.tooltip}
      class={button + " size-8 shrink-0 " + (p.class ?? "")}
      disabled={p.disabled || p.opening} busy={p.opening} onPress={p.onPress}>
      <Image src={icon(p.opening ? p.openingIcon ?? "Loading" : "http")}
        class={"size-5 " + (p.failed ? "tint-[#f56c6c]" : "tint-success") +
          (p.opening && !reduceMotion() ? " animate-spin" : "")} />
    </Button>
  )
}
