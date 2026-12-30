export const row = "flex-row items-center gap-2"
export const font = "text-sm text-foreground"
export const faint = "text-xs text-muted-foreground"
export const outline = "rounded-md border border-border bg-card"
export const panel =
  "flex-1 min-h-0 min-w-0 overflow-hidden rounded-md border border-border bg-card"
export const button =
  "rounded-md justify-center items-center hover:bg-accent active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40"
export const footer = "flex-row flex-wrap items-center gap-2 px-3 py-2 border-t border-border"
export const editorLook = {
  class: "flex-1 min-h-0 bg-editor text-log-text",
  classes: {
    gutter: "bg-editor",
    lineNumber: "text-log-text/75",
    activeLineNumber: "text-log-text",
    line: "text-log-text",
    caret: "bg-log-text",
    content: "bg-editor",
    selection: "bg-primary/35",
    activeLine: "bg-log-text/5",
  },
}

export const monacoEditorLook = {
  ...editorLook,
  classes: {
    ...editorLook.classes,
    gutter: "bg-editor pl-6 pr-0",
    lineNumber: "text-[#237893] dark:text-[#858585]",
    activeLineNumber: "text-[#0b216f] dark:text-[#c6c6c6]",
    activeLine: "bg-editor",
    content: "bg-editor pl-0",
  },
}
