import { Image, Text, View } from "nsh"
import CircleCloseFilled from "./CircleCloseFilled.svg"
import InfoFilled from "./InfoFilled.svg"
import WarningFilled from "../../../../assets/icons/element-plus/WarningFilled.svg"

const variants = {
  error: { icon: CircleCloseFilled, tint: "tint-error-label", text: "text-error-label", background: "bg-error-alert" },
  info: { icon: InfoFilled, tint: "tint-muted-foreground", text: "text-muted-foreground", background: "bg-muted" },
  warning: { icon: WarningFilled, tint: "tint-brew-warning", text: "text-brew-warning", background: "bg-brew-warning/10" },
}

export function Alert(p: { type: keyof typeof variants; id?: string; text: string }) {
  const variant = () => variants[p.type]
  return <View class={"shrink-0 flex-row items-center gap-2 px-4 py-2 rounded-lg " + variant().background}>
    <Image class={"shrink-0 size-4 " + variant().tint} src={variant().icon} />
    <Text testID={p.id} accessibilityLiveRegion={p.type === "error" ? "assertive" : "polite"}
      class={"flex-1 text-sm leading-6 " + variant().text}>{p.text}</Text>
  </View>
}
