import { setColorScheme, setTheme } from "nsh"
import themeTokens from "./tokens.json"

export const accents = { blue: "#409eff", green: "#07855c", violet: "#7255bb", amber: "#aa6520" }
export type ColorScheme = "system" | "dark" | "light"

export function applyAppearance(theme: ColorScheme, choice: string): string {
  setColorScheme(theme)
  const accent =
    accents[choice as keyof typeof accents] ||
    (/^#[0-9a-f]{6}$/i.test(choice) ? choice : accents.blue)
  const { light, dark } = themeTokens.cssVars
  const colors = (base: typeof light) => ({
    ...base,
    primary: accent === accents.blue ? base.primary : accent,
    ring: accent,
    "primary-hover": accent === accents.blue ? base["primary-hover"] : accent,
  })
  setTheme({
    cssVars: { theme: themeTokens.cssVars.theme, light: colors(light), dark: colors(dark) },
  })
  return accent
}
