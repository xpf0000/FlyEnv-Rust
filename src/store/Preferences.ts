import { platform, signal } from "nsh"
import { setLocale } from "nsh/i18n"
import { locale } from "../lang/index"
import { request, type AppPreferences } from "../bridge"
import { accents, applyAppearance } from "../theme/index"

export type Preferences = AppPreferences
export const settings = signal<Preferences>({ locale: "en", theme: "system", accent: accents.blue })
export const trayStyle = () => settings().trayStyle ?? (platform.os === "linux" ? "classic" : "modern")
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
