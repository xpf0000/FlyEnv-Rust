export const row = "flex-row items-center gap-2"
export const font = "text-sm text-foreground"
export const faint = "text-xs text-muted-foreground"
export const outline = "rounded-md border border-border bg-card"
export const panel =
  "flex-1 min-h-0 min-w-0 overflow-hidden rounded-md border border-border bg-card"
export const button =
  "rounded-md justify-center items-center hover:bg-accent active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40"
export const footer = "flex-row flex-wrap items-center gap-2 px-3 py-2 border-t border-border"
// FlyEnv's default editorConfig uses a 16 pt code face at double line height.
export const editorLook = {
  fontSize: 16,
  lineHeight: 32,
  fontFamily: "monospace",
  class: "flex-1 min-h-0 bg-editor",
  classes: {
    gutter: "bg-editor",
    content: "bg-editor",
    selection: "bg-primary/35",
    activeLine: "bg-muted/35",
  },
}
