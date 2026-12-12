import { setColorScheme, setTheme } from "nsh"
import type { EditorTheme } from "../bridge"
import themeTokens from "./tokens.json"

export const accents = { blue: "#409eff", green: "#07855c", violet: "#7255bb", amber: "#aa6520" }
export type ColorScheme = "system" | "dark" | "light"

// Override only editor tokens. Auto leaves both variants intact so system
// appearance changes still reach every editor without remounting documents.
function editorColors(choice: EditorTheme) {
  if (choice === "auto") return {}
  const { light, dark } = themeTokens.cssVars
  const base = choice === "vs-light" || choice === "hc-light" ? light : dark
  const tokens = Object.fromEntries(Object.entries(base)
    .filter(([name]) => name === "editor" || name.startsWith("log-")))
  if (choice === "hc-black") return { ...tokens, editor: "#000000", "log-text": "#ffffff", "log-number": "#ffffff" }
  if (choice === "hc-light") return { ...tokens, editor: "#ffffff", "log-text": "#292929" }
  return tokens
}

export function applyAppearance(theme: ColorScheme, choice: string, appFont?: string, editor: EditorTheme = "auto"): string {
  setColorScheme(theme)
  const accent =
    accents[choice as keyof typeof accents] ||
    (/^#[0-9a-f]{6}$/i.test(choice) ? choice : accents.blue)
  const { light, dark } = themeTokens.cssVars
  const overrides = editorColors(editor)
  const colors = (base: typeof light) => ({
    ...base,
    ...overrides,
    primary: accent === accents.blue ? base.primary : accent,
    ring: accent,
    "primary-hover": accent === accents.blue ? base["primary-hover"] : accent,
  })
  setTheme({
    cssVars: { theme: { ...themeTokens.cssVars.theme, "font-sans": appFont || "system-ui" }, light: colors(light), dark: colors(dark) },
  })
  return accent
}
