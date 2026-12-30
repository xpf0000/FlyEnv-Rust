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
  if (choice === "hc-black") return {
    ...tokens, editor: "#000000", "log-text": "#ffffff", "log-number": "#ffffff",
    "log-line-number": "#ffffff", "log-current-number": "#f38518",
  }
  if (choice === "hc-light") return {
    ...tokens, editor: "#ffffff", "log-text": "#292929",
    "log-line-number": "#292929", "log-current-number": "#006bbd",
  }
  return tokens
}

export function applyAppearance(theme: ColorScheme, choice: string, appFont?: string, editor: EditorTheme = "auto"): string {
  setColorScheme(theme)
  const accent =
    accents[choice as keyof typeof accents] ||
    (/^#[0-9a-f]{6}$/i.test(choice) ? choice : accents.blue)
  const { light, dark } = themeTokens.cssVars
  const overrides = editorColors(editor)
  // Element Plus mixes the accent with its solid button background.
  // A translucent hover would let the colored settings panel show through.
  function helperButton(base: typeof light, opacity: number) {
    const color = accent === accents.blue ? base.primary : accent
    const background = base["onboarding-card"]
    return "#" + [1, 3, 5].map(i => Math.round(parseInt(color.slice(i, i + 2), 16) * opacity
      + parseInt(background.slice(i, i + 2), 16) * (1 - opacity)).toString(16).padStart(2, "0")).join("")
  }
  // XTerm paints the selection color directly. AppKit and GTK in NSH
  // 0.8.1 blend the tint at 30% over the terminal's card background.
  function helperSelectionTint(base: typeof light) {
    const target = base["helper-terminal-selection"]
    return "#" + [1, 3, 5].map(i => {
      const fill = parseInt(target.slice(i, i + 2), 16)
      const background = parseInt(base.card.slice(i, i + 2), 16)
      const tint = Math.round((fill - .7 * background) / .3)
      return Math.max(0, Math.min(255, tint)).toString(16).padStart(2, "0")
    }).join("")
  }
  const colors = (base: typeof light) => ({
    ...base,
    "helper-button-hover": helperButton(base, .1),
    "helper-button-edge": helperButton(base, .3),
    "helper-terminal-selection": helperSelectionTint(base),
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
