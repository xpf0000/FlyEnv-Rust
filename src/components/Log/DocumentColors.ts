import { context } from "nsh"
import type { EditorDecoration, EditorRange } from "nsh/base"
import type { EditorTheme } from "../../bridge"
import { editorConfig } from "../../store/Preferences"
import { logDecorations } from "./Ini"

// A page supplies only the languages it uses. Keep the existing editor
// and log palette when the page has not opted into these file colors.
type Painter = (lines: string[], range: EditorRange, theme: EditorTheme) => EditorDecoration[]
export const DocumentColors = context<{ ini?: typeof iniColors; yaml?: Painter }>({})
export const iniColors = (lines: string[], range: EditorRange) => logDecorations(lines, range, "monaco", editorConfig().theme)

export const lineNumbers = {
  lineNumber: "text-log-line-number",
  activeLineNumber: "text-log-current-number",
}
