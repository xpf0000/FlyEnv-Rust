import { signal } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations as Antigravity } from "./Antigravity/Wire"
import type { Operations as Copilot, Skill } from "./CopilotCli/Wire"

export type SkillClient = Pick<ModuleClient<Installation, Copilot>, "specific">
type Prepare = () => Promise<Antigravity["prepareSkillsDir"]["result"]>
type Mode = "code" | "both" | "preview"
export type SkillState = ReturnType<typeof createSkillState>

export function createSkillState(client: SkillClient, current: () => boolean, prepare?: Prepare) {
  const rows = signal<Skill[]>([])
  const ready = signal(!prepare)
  const loading = signal(false)
  const locating = signal(false)
  const reading = signal(false)
  const saving = signal(false)
  const item = signal<Skill | null>(null)
  const text = signal("")
  const original = signal("")
  const writable = signal(false)
  const mode = signal<Mode>("both")
  const dirty = () => writable() && text() !== original()
  const inUse = () => loading() || reading() || saving() || locating()
  let disposed = false
  let generation = 0
  let revision = ""
  const active = () => !disposed && current()
  const failed = () => notify("operationFailed", undefined, true)

  async function refresh() {
    if (!active() || loading() || item()) return
    loading.set(true)
    try {
      if (prepare && !ready()) {
        try {
          const ok = await prepare()
          if (!active()) return
          ready.set(ok)
          if (!ok) failed()
        } catch {
          if (!active()) return
          failed()
        }
      }
      const list = await client.specific("listSkills", {})
      if (active()) rows.set(list)
    } catch {
      if (active()) failed()
    } finally {
      if (!disposed) loading.set(false)
    }
  }

  async function locate(entry?: Skill, reveal = false) {
    if (!active() || locating() || (entry ? !entry.located : !ready())) return
    locating.set(true)
    try {
      const ok = entry ? await client.specific(reveal ? "revealSkillFile" : "openSkillDir", { id: entry.id })
        : await client.specific("openSkillsDir", {})
      if (!ok && active()) failed()
    } catch {
      if (active()) failed()
    } finally {
      if (!disposed) locating.set(false)
    }
  }

  function close() {
    if (saving()) return
    generation++
    item.set(null)
    reading.set(false)
    writable.set(false)
    revision = ""
    original.set("")
    text.set("")
  }

  async function view(entry: Skill) {
    if (!active() || loading() || item()) return
    const epoch = ++generation
    item.set(entry)
    reading.set(true)
    try {
      const doc = await client.specific("readSkill", { id: entry.id })
      if (!active() || generation !== epoch) return
      text.set(doc.missing ? "# " + t("aiSkills.missing") : doc.text)
      original.set(text())
      revision = doc.revision
      writable.set(doc.editable && !entry.builtin && !doc.missing)
    } catch {
      if (!active() || generation !== epoch) return
      text.set("# " + t("aiSkills.failed"))
    } finally {
      if (!disposed && generation === epoch) reading.set(false)
    }
  }

  async function save() {
    const entry = item()
    if (!active() || !entry || !dirty() || saving()) return
    const snapshot = text()
    saving.set(true)
    try {
      const next = await client.specific("saveSkill", { id: entry.id, text: snapshot, revision })
      if (!active()) return
      revision = next
      original.set(snapshot)
      notify("success")
    } catch {
      if (active()) failed()
    } finally {
      if (!disposed) saving.set(false)
    }
  }

  return { rows, ready, loading, reading, saving, locating, item, text, writable, mode,
    refresh, locate, view, close, save, inUse, dirty, dispose() { disposed = true; generation++ } }
}
