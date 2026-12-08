import { signal } from "nsh"
import { setLocale } from "nsh/i18n"
import { locale, type Locale } from "../lang/index"
import { request } from "../bridge"
import { accents, applyAppearance, type ColorScheme } from "../theme/index"

export interface Preferences {
  locale: Locale
  theme: ColorScheme
  accent: string
}
export const settings = signal<Preferences>({ locale: "en", theme: "system", accent: accents.blue })
export function applySettings(p: Preferences) {
  locale.set(p.locale)
  setLocale(p.locale)
  const accent = applyAppearance(p.theme, p.accent)
  settings.set({ ...p, accent })
}
let serial = Promise.resolve()
export function saveSettings(p: Preferences): Promise<void> {
  applySettings(p)
  const write = serial.then(() => request<Preferences>("settings.save", { ...p })).then(() => {})
  serial = write.catch(() => {})
  return write
}
