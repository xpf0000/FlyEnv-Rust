import { setColorScheme, setTheme, signal } from "nsh"
import { setLocale } from "nsh/i18n"
import { locale, type Locale } from "./i18n"
import { request } from "./bridge"
import themeTokens from "./theme.json"

export interface Preferences {
  locale: Locale
  theme: "system" | "dark" | "light"
  accent: string
}
export const accents = { blue: "#409eff", green: "#07855c", violet: "#7255bb", amber: "#aa6520" }
export const settings = signal<Preferences>({ locale: "en", theme: "system", accent: accents.blue })
export function applySettings(p: Preferences) {
  locale.set(p.locale)
  setLocale(p.locale)
  setColorScheme(p.theme)
  const accent =
    accents[p.accent as keyof typeof accents] ||
    (/^#[0-9a-f]{6}$/i.test(p.accent) ? p.accent : accents.blue)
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
  settings.set({ ...p, accent })
}
let serial = Promise.resolve()
export function saveSettings(p: Preferences): Promise<void> {
  applySettings(p)
  const write = serial.then(() => request<Preferences>("settings.save", { ...p })).then(() => {})
  serial = write.catch(() => {})
  return write
}
