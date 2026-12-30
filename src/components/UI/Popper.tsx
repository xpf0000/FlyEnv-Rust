import { signal, Text, View } from "nsh"

// The dark Element Plus tooltip uses a solid fill. The light variant and
// el-popover share their panel and border, but only the latter has a shadow.
export const tooltipPanel = "rounded bg-helper-heading px-3 py-1.5"
export const popoverPanel = "rounded border border-helper-popover-border bg-helper-popover"

export function PopperText(p: { text: string; kind: "popover" | "light" | "dark"; maxWidth?: number }) {
  const chinese = () => /[\u3400-\u9fff]/.test(p.text)
  const wrapped = signal(false)
  // Element Plus keeps the whole max-w-xs box after wrapping. NSH normally
  // shrinks the measured text box to its longest painted line instead.
  return (
    <Text
      class={"text-base " + (chinese() ? "font-light " : "font-normal ") +
        (p.kind === "popover" ? "leading-[22.4px] text-dialog-foreground" :
          p.kind === "light" ? "leading-5 text-black dark:text-white" : "leading-5 text-dialog")}
      style={{ letterSpacing: chinese() ? 0.32 : 0, maxWidth: p.maxWidth, width: wrapped() ? p.maxWidth : undefined }}
      onTextLayout={p.maxWidth ? ({ lines }) => wrapped.set(lines.length > 1) : undefined}
    >{p.text}</Text>
  )
}

export function PopperArrow(p: { edge: "top" | "bottom" | "left"; solid?: boolean; center?: number }) {
  return (
    <View
      class={"pointer-events-none absolute size-2.5 rotate-45 rounded-[1px] " +
        (p.solid ? "bg-helper-heading " : "bg-helper-popover border-helper-popover-border " +
          (p.edge === "left" ? "border-l border-b " : p.edge === "top" ? "border-l border-t " : "border-r border-b ")) +
        (p.edge === "left" ? "-left-[5px] top-1/2 -mt-[5px]" :
          (p.edge === "top" ? "-top-[5px] " : "-bottom-[5px] ") +
          (p.center === undefined ? "left-1/2 -ml-[5px]" : ""))}
      style={p.center !== undefined ? { left: p.center - 5 } : undefined}
    />
  )
}
