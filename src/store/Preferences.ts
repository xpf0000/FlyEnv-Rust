import { platform, signal } from "nsh"
import { setLocale } from "nsh/i18n"
import { locale } from "../lang/index"
import { request, type AppPreferences } from "../bridge"
import { accents, applyAppearance } from "../theme/index"

export type Preferences = AppPreferences
export const settings = signal<Preferences>({ locale: "en", theme: "system", accent: accents.blue })
export const trayStyle = () => settings().trayStyle ?? (platform.os === "linux" ? "classic" : "modern")
let baselineKnown = false

function applySettings(p: Preferences) {
  locale.set(p.locale)
  setLocale(p.locale)
  const accent = applyAppearance(p.theme, p.accent)
  settings.set({ ...p, accent })
  baselineKnown = true
}
let serial = Promise.resolve()
function queue(task: () => Promise<void>): Promise<void> {
  const result = serial.then(task)
  serial = result.catch(() => {})
  return result
}

export function loadSettings(isCurrent: () => boolean): Promise<void> {
  return queue(async () => {
    try {
      const stored = await request<Preferences>("settings.get")
      if (isCurrent()) applySettings(stored)
    } catch (error) {
      if (!isCurrent()) return
      baselineKnown = false
      throw error
    }
  })
}

export function saveSettings(changes: Partial<Preferences>): Promise<void> {
  return queue(async () => {
    const baseline = baselineKnown ? settings() : await request<Preferences>("settings.get")
    const saved = await request<Preferences>("settings.save", { ...baseline, ...changes })
    applySettings(saved)
  })
}
