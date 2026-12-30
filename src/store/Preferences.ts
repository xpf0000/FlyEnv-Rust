import { localeSettings, platform, signal } from "nsh"
import { setLocale } from "nsh/i18n"
import { languagePack, locale } from "../lang/index"
import { request, type AppPreferencePatch, type AppPreferences, type EditorConfig, type LanguagePack, type LanguageQuery, type SettingsReadOptions, type LegacyPreferenceCommit } from "../bridge"
import { accents, applyAppearance } from "../theme/index"

export type Preferences = AppPreferences
export const settings = signal<Preferences>({ locale: "en", theme: "system", accent: accents.blue })
export const trayStyle = () => settings().trayStyle ?? (platform.os === "linux" ? "classic" : "modern")

function matches(pack: LanguagePack | undefined, code: string) {
  return pack?.locale === code || pack?.requestedLocale === code
}

function prepare(code: string, refresh = false) {
  if (code === "en" || code === "zh-CN") return undefined
  const active = languagePack()
  if (!refresh && matches(active, code)) return active
  return request<LanguagePack>("settings.language", { locale: code } satisfies LanguageQuery).then(pack => {
    if ((pack.requestedLocale ?? pack.locale) !== code) throw new Error("Mismatched language response")
    return pack
  })
}

function applySettings(p: Preferences, pack?: LanguagePack) {
  const active = pack ?? (matches(languagePack(), p.locale) ? languagePack() : undefined)
  const code = active?.locale ?? (p.locale === "zh-CN" ? "zh-CN" : "en")
  languagePack.set(active)
  locale.set(code)
  setLocale(code)
  const accent = applyAppearance(p.theme, p.accent, p.appFont, p.editorConfig?.theme)
  settings.set({ ...p, accent })
}
let serial = Promise.resolve()
function queue(task: () => Promise<void>): Promise<void> {
  const result = serial.then(task)
  serial = result.catch(() => {})
  return result
}

export function loadSettings(isCurrent: () => boolean, languageError?: (error: unknown) => void): Promise<void> {
  return queue(async () => {
    try {
      const options: SettingsReadOptions = { systemLocale: localeSettings().languages[0] ?? "en" }
      const stored = await request<Preferences>("settings.get", options)
      if (!isCurrent()) return
      let pack: LanguagePack | undefined
      try {
        pack = await prepare(stored.locale)
      } catch (error) {
        // Keep the saved choice for a future refresh. Never rewrite a broken
        // user dictionary or repeatedly warn on unrelated preference edits.
        if (!isCurrent()) return
        applySettings(stored)
        if (languageError) return languageError(error)
        throw error
      }
      if (isCurrent()) applySettings(stored, pack)
    } catch (error) {
      if (!isCurrent()) return
      throw error
    }
  })
}

export const defaultEditor: EditorConfig = { theme: "auto", fontSize: 16, lineHeight: 2 }
export const editorConfig = () => settings().editorConfig ?? defaultEditor

async function applyCommitted(saved: Preferences, pack?: LanguagePack) {
  // A different window can change the language between read and patch.
  if (!matches(pack, saved.locale) && saved.locale !== settings().locale) {
    try {
      pack = await prepare(saved.locale)
    } catch (error) {
      applySettings(saved)
      throw error
    }
  }
  applySettings(saved, matches(pack, saved.locale) ? pack : undefined)
}

export function saveSettings(changes: AppPreferencePatch): Promise<void> {
  return queue(async () => {
    const pack = changes.locale ? await prepare(changes.locale) : undefined
    const current = settings()
    const edit = pack ? { ...changes, locale: pack.locale } : changes
    const patch = current.themeInherited ? { systemLocale: current.locale, ...edit } : edit
    const saved = await request<Preferences>("settings.patch", patch)
    await applyCommitted(saved, pack)
  })
}

// A refresh requested from an older page may finish after another selection.
export function refreshLanguage(code: string): Promise<void> {
  return queue(async () => {
    if (settings().locale !== code) return
    const pack = await prepare(code, true)
    if (settings().locale === code) applySettings(settings(), pack)
  })
}

export function importLegacyPreferences(token: string): Promise<void> {
  return queue(async () => {
    const committed = await request<LegacyPreferenceCommit>("settings.applyLegacyPreferences", { token })
    await applyCommitted(committed.settings)
  })
}
