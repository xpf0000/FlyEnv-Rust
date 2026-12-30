import { type Bounds, signal, Text, type TextLayoutLine, windowSize } from "nsh"
import { Button, HoverCard, Tooltip } from "nsh/base"
import { Tip } from "../UI/Buttons"
import { cardShadow } from "../UI/ModuleCard"
import { PopperArrow, popoverPanel, tooltipPanel } from "../UI/Popper"
import { t } from "../../lang"

interface Props {
  suffix: string
  directory: string
  disabled: boolean
  open(): void
  textClass: string
  overflow?: boolean
  error?: string
  keepColumns?: boolean
  below?: boolean
}

// The table tip uses the cell, while Vue anchors the error to the entire
// inline label. Measure the text in the open tip, scaled from 16pt to the
// row's 14pt. Leave room at the window edge when the path is very long.
function labelPosition() {
  const linkWidth = signal(0)
  const fullWidth = signal(0)
  const room = signal(Infinity)
  const below = signal(false)
  const multiline = signal(false)
  return {
    label: ({ lines }: { lines: TextLayoutLine[] }) =>
      fullWidth.set(lines.reduce((width, line) => width + line.bounds.size.width, 0) * 14 / 16),
    link: ({ bounds }: { bounds: Bounds }) => linkWidth.set(bounds.size.width),
    below,
    multiline,
    measure: ({ lines }: { lines: TextLayoutLine[] }) => multiline.set(lines.length > 1),
    panel: ({ bounds, placement }: { bounds: Bounds; placement: string }) => {
      below.set(placement === "bottom")
      room.set(windowSize().width - 10 - bounds.origin.x - bounds.size.width)
    },
    shift: () => Math.max(0, Math.min(room(), (fullWidth() - linkWidth()) / 2)),
  }
}

export function InstallationPath(p: Props) {
  const clipped = p.overflow ? signal(false) : undefined
  const position = p.overflow && p.error ? labelPosition() : undefined
  const placement = () => p.below ? "bottom" : "top"
  const errorStyle = "rounded shadow-md border border-border bg-popover p-3"
  // VersionErrorTips.vue renders the diagnostic inside a normal inline span.
  // Collapse HTML whitespace in that popover only. Keep the full command
  // output, line breaks and stderr in the row's accessibility description.
  const errorText = () => position ? p.error?.replace(/[ \r\n\t\f]+/g, " ").replace(/^ | $/g, "") : p.error
  const message = () => (
    <Text onTextLayout={position?.measure}
      style={position?.multiline() ? { width: Math.max(1, windowSize().width / 2 - 26) } : undefined}
      class={position ? "select-text text-base leading-[22.4px] text-dialog-foreground" : p.keepColumns
      ? "select-text text-base text-popover-foreground"
      : "select-text text-sm text-popover-foreground"}>{errorText()}</Text>
  )
  // ServiceManager/index.vue has both table overflow and a version popover.
  // The full path appears immediately, but only when its cell is truncated.
  const tip = () => {
    if (clipped) return (
      <Tooltip testID={"installation-overflow-" + p.suffix} disabled={!clipped()}
        placement="top" delay={0} offset={p.error ? 10 : 6}
        class={tooltipPanel} style={{ maxWidth: windowSize().width - 20 }}>
        <Text class="text-base leading-5 text-dialog" onTextLayout={position?.label}>{p.directory}</Text>
        <PopperArrow edge="bottom" solid />
      </Tooltip>
    )
    if (!p.error) return <Tip text={p.directory} />
    return (
      <Tooltip delay={600} placement={placement()}
        class={p.keepColumns ? errorStyle : "max-w-[420px] rounded-md border border-border bg-popover px-3 py-2"}
        style={p.keepColumns ? { maxWidth: windowSize().width / 2 } : undefined}>
        {message()}
      </Tooltip>
    )
  }
  const size = () => {
    if (!p.error) return "group h-10"
    if (!p.keepColumns) return "h-10"
    return clipped?.() ? "h-8 self-stretch" : "h-8 self-start max-w-full"
  }
  const path = () => (
    <Button
      testID={(p.error ? "open-invalid-" : "open-installation-") + p.suffix}
      accessibilityLabel={t("serviceTable.open") + " · " + p.directory}
      accessibilityDescription={p.error}
      onLayout={position?.link}
      disabled={p.disabled}
      onPress={p.open}
      tooltip={tip()}
      class={size() + " justify-center rounded active:opacity-70 focus-visible:outline"}>
      <Text class={p.textClass} style={{ numberOfLines: 1 }}
        onTextLayout={clipped ? ({ lines }) => clipped.set(lines[0]?.text !== p.directory) : undefined}>
        {p.directory}
      </Text>
    </Button>
  )
  if (!position) return path()
  return (
    <HoverCard placement={placement()} openDelay={600} closeDelay={200} offset={4}
      class="self-stretch" popupClass={popoverPanel + " p-3"}
      onPosition={position.panel} popupStyle={{
        maxWidth: windowSize().width / 2,
        boxShadow: cardShadow(),
        transform: [{ translateX: clipped?.() ? position.shift() : 0 }],
      }} trigger={path()}>
      {message()}
      <PopperArrow edge={position.below() ? "top" : "bottom"} />
    </HoverCard>
  )
}
