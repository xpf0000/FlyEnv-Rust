import { colorScheme, context, View, type JSX } from "nsh"
import tokens from "../../theme/tokens.json"
import { font, panel } from "./styles"

// A page opts into the original el-card and el-table appearance together.
// el-table-v2 inherits the card text, whereas el-table sets its own color.
const heading = "text-sm font-semibold text-muted-foreground"
export const CardAppearance = context({
  panel, divider: "border-border", title: font, body: font, heading,
  invalidPath: "text-sm text-destructive",
  staticHeading: heading, rowLine: "border-border", rowHover: "hover:bg-accent",
  segmented: false,
})
export const raisedAppearance = {
  panel: "flex-1 min-h-0 min-w-0 overflow-hidden rounded border border-helper-popover-border bg-card",
  divider: "border-helper-popover-border",
  title: "text-sm text-helper-heading",
  body: "text-sm text-dialog-foreground",
  invalidPath: "text-sm text-error-label",
  heading: "text-sm font-semibold text-helper-secondary",
  staticHeading: "text-sm font-bold text-helper-secondary",
  rowLine: "border-module-table-line",
  rowHover: "hover:bg-dropdown-focus",
  segmented: true,
}

// Element Plus shares --el-box-shadow-light across cards and popovers.
export const cardShadow = () => [{
  x: 0, y: colorScheme() === "dark" ? 0 : 2, blur: 12,
  color: tokens.cssVars[colorScheme()]["site-shadow"],
}]

// The clipping of a scroll view or editor must stay inside the shadow.
export function RaisedCard(p: { children?: JSX.Element }) {
  return (
    <View class="flex-1 min-h-0 min-w-0 rounded bg-card" style={{ boxShadow: cardShadow() }}>
      {p.children}
    </View>
  )
}
