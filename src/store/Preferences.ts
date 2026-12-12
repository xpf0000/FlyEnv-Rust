import { platform, signal } from "nsh"
import { setLocale } from "nsh/i18n"
import { locale } from "../lang/index"
import { request, type AppPreferences, type EditorConfig } from "../bridge"
import { accents, applyAppearance } from "../theme/index"

export type Preferences = AppPreferences
export const settings = signal<Preferences>({ locale: "en", theme: "system", accent: accents.blue })
export const trayStyle = () => settings().trayStyle ?? (platform.os === "linux" ? "classic" : "modern")
let baselineKnown = false

function applySettings(p: Preferences) {
  locale.set(p.locale)
  setLocale(p.locale)
  const accent = applyAppearance(p.theme, p.accent, p.appFont, p.editorConfig?.theme)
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

export const defaultEditor: EditorConfig = { theme: "auto", fontSize: 16, lineHeight: 2 }
export const editorConfig = () => settings().editorConfig ?? defaultEditor
type Changes = Partial<Omit<Preferences, "editorConfig">> & { editorConfig?: Partial<EditorConfig> }

export function saveSettings(changes: Changes): Promise<void> {
  return queue(async () => {
    const baseline = baselineKnown ? settings() : await request<Preferences>("settings.get")
    const { editorConfig: editor, ...rest } = changes
    const next = { ...baseline, ...rest }
    if (editor) next.editorConfig = { ...(baseline.editorConfig ?? defaultEditor), ...editor }
    const saved = await request<Preferences>("settings.save", next)
    applySettings(saved)
  })
}
