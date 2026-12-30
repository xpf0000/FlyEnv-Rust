import { Image, reduceMotion, Text, type JSX } from "nsh"
import { Button, Link, Tooltip } from "nsh/base"
import { icon } from "./icons"
import { button } from "./styles"

export function Tip(p: { text: string; fileTool?: boolean }) {
  return (
    <Tooltip placement={p.fileTool ? "top" : "bottom"} delay={p.fileTool ? 600 : undefined} class="rounded-md border border-border bg-popover px-2 py-1">
      <Text class="text-xs text-popover-foreground">{p.text}</Text>
    </Tooltip>
  )
}
export function Glyph(p: { name: string; size?: number; active?: boolean; success?: boolean; onPrimary?: boolean; spinning?: boolean }) {
  return (
    <Image
      src={icon(p.name)}
      style={{ width: p.size ?? 18, height: p.size ?? 18 }}
      class={(p.onPrimary ? "tint-primary-foreground" : p.success ? "tint-success" : p.active ? "tint-primary" : "tint-foreground") +
        (p.spinning && !reduceMotion() ? " animate-spin" : "")}
    />
  )
}
export function IconButton(p: {
  name: string
  success?: boolean
  size?: number
  fileTool?: boolean
  toolWidth?: number
  class?: string
  joined?: "first" | "middle" | "last"
  accessory?: JSX.Element
  label: string
  hint?: string
  onPress: () => void
  disabled?: boolean
  loading?: boolean
  id?: string
}) {
  return (
    <Button
      testID={p.id}
      accessibilityLabel={p.label}
      tooltip={<Tip text={p.hint ?? p.label} fileTool={p.fileTool} />}
      onPress={p.onPress}
      disabled={p.disabled}
      busy={p.loading}
      style={p.toolWidth || p.joined ? {
        width: p.toolWidth,
        ...(p.joined && p.joined !== "first"
          ? { marginLeft: -1, borderTopLeftRadius: 0, borderBottomLeftRadius: 0 } : {}),
        ...(p.joined && p.joined !== "last"
          ? { borderTopRightRadius: 0, borderBottomRightRadius: 0 } : {}),
      } : undefined}
      class={button + (p.fileTool ? " w-12 h-8 border border-border bg-card" : " size-8") +
        (p.joined ? " hover:z-10 active:z-10 focus-visible:z-10" : "") + (p.class ? " " + p.class : "")}
    >
      <Glyph name={p.name} success={p.success} size={p.size} spinning={p.loading} />
      {p.accessory}
    </Button>
  )
}
export function Action(p: {
  label: string
  onPress: () => void
  disabled?: boolean
  primary?: boolean
  tone?: "warning" | "destructive"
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
        (p.tone === "warning" ? "border-warning bg-warning hover:bg-warning" :
         p.tone === "destructive" ? "border-destructive bg-destructive hover:bg-destructive" :
         p.primary ? "border-primary bg-primary hover:bg-primary-hover" : "border-border bg-card")
      }
    >
      <Text class={p.tone ? "text-xs text-card" : p.primary ? "text-xs text-primary-foreground" : "text-xs text-foreground"}>
        {p.label}
      </Text>
    </Button>
  )
}

export function ExternalLink(p: { id: string; label: string; href: string }) {
  return (
    <Link
      testID={p.id}
      href={p.href}
      accessibilityLabel={p.label}
      class="min-w-0 rounded py-1 hover:bg-accent active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring"
    >
      <Text class="text-sm text-foreground underline">{p.label}</Text>
    </Link>
  )
}
