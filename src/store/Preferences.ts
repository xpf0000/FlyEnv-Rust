import { platform, signal } from "nsh"
import { setLocale } from "nsh/i18n"
import { locale } from "../lang/index"
import { request, type AppPreferencePatch, type AppPreferences, type EditorConfig, type LegacyPreferenceCommit } from "../bridge"
import { accents, applyAppearance } from "../theme/index"

export type Preferences = AppPreferences
export const settings = signal<Preferences>({ locale: "en", theme: "system", accent: accents.blue })
export const trayStyle = () => settings().trayStyle ?? (platform.os === "linux" ? "classic" : "modern")

function applySettings(p: Preferences) {
  locale.set(p.locale)
  setLocale(p.locale)
  const accent = applyAppearance(p.theme, p.accent, p.appFont, p.editorConfig?.theme)
  settings.set({ ...p, accent })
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
      throw error
    }
  })
}

export const defaultEditor: EditorConfig = { theme: "auto", fontSize: 16, lineHeight: 2 }
export const editorConfig = () => settings().editorConfig ?? defaultEditor
export function saveSettings(changes: AppPreferencePatch): Promise<void> {
  return queue(async () => {
    const saved = await request<Preferences>("settings.patch", changes)
    applySettings(saved)
  })
}

export function importLegacyPreferences(token: string): Promise<void> {
  return queue(async () => {
    const committed = await request<LegacyPreferenceCommit>("settings.applyLegacyPreferences", { token })
    applySettings(committed.settings)
  })
}
