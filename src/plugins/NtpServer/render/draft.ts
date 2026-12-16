// Config.vue keeps incomplete text in the form. Only a valid edit updates the
// shared JSON draft. Fields not owned by this form stay in the source object.
import { effect, signal, untracked } from "nsh"
import type { DocumentController } from "../../../core/Module/DocumentController"
import { parseConfig, parseFrozenTime, settingsFromConfig, updateConfig, type NtpSettings } from "../config"
import { t } from "./lang"

export function localTime(value: string) {
  const date = parseFrozenTime(value)
  if (!date) return null
  return new Date(date.getTime() - date.getTimezoneOffset() * 60000).toISOString().slice(0, 19)
}

export function selectedTime(value: string) {
  const local = value.length === 10 ? value + "T00:00:00" : value
  const date = new Date(local)
  if (!Number.isFinite(date.valueOf())) return
  const iso = date.toISOString()
  if (localTime(iso) === local) return iso
}

export function commonDraft(document: DocumentController) {
  const settings = signal<NtpSettings>()
  const portInput = signal("")
  const upstreamInput = signal("")
  const draftError = signal("")
  let source: string | undefined
  let session: object | undefined

  function change(patch: Partial<NtpSettings>) {
    const previous = settings()
    if (!previous || document.loading()) return
    const form = { ...previous, ...patch }
    if (form.mode === "frozen" && !parseFrozenTime(form.frozenTime)) {
      form.frozenTime = new Date().toISOString()
    }
    settings.set(form)
    try {
      const next = updateConfig(parseConfig(document.draft()), form)
      source = JSON.stringify(next, null, 2) + "\n"
      document.draft.set(source)
      draftError.set("")
    } catch (error) {
      const message = (error as Error).message
      draftError.set(message === "invalidFrozenTime" ? "" : t(message))
    }
  }

  // Re-entering Common, switching document or importing a file rebuilds
  // the fields. Do not reparse our own edits and lose pending input.
  effect(() => {
    const text = document.draft()
    const current = document.editSession()
    if (source === text && session === current) return
    session = current
    source = text
    untracked(() => {
      try {
        const form = settingsFromConfig(parseConfig(text))
        portInput.set(String(form.port))
        upstreamInput.set(form.upstreamServers.split("\n").join(", "))
        settings.set(form)
        draftError.set("")
        if (form.mode === "frozen" && !parseFrozenTime(form.frozenTime)) change({})
      } catch {
        settings.set(undefined)
        draftError.set(t("invalidConfig"))
      }
    })
  })

  function port(value: string) {
    portInput.set(value)
    change({ port: /^\d+$/.test(value) ? Number(value) : NaN })
  }
  function upstream(value: string) {
    upstreamInput.set(value)
    change({ upstreamServers: value.replace(/[,，]/g, "\n") })
  }
  return { settings, portInput, upstreamInput, draftError, change, port, upstream }
}
