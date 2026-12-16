import { signal } from "nsh"
import { confirm } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { label } from "./lang"
import type { HermesState } from "./State"
import type { Installed, Page, Selection } from "./Wire"

export const sources = ["all", "official", "skills-sh", "well-known", "github", "clawhub", "lobehub"]
function source() {
  return {
    page: signal<Page>({ currentPage: 1, total: 0, totalPages: 1, list: [] }),
    size: signal(20), loading: signal(false), generation: 0, query: "",
  }
}
export type SkillState = ReturnType<typeof createSkills>
export function createSkills(state: HermesState) {
  const { client, current } = state
  const installed = signal<Installed[]>([])
  const loading = signal(false)
  const action = signal(false)
  const tab = signal("installed")
  const stores = new Map(sources.map(name => [name, source()] as const))
  const online = () => stores.get(tab()) ?? stores.get("all")!
  const search = signal("")
  const query = signal("")
  const inspected = signal<string | null>(null)
  const cache = new Map<string, string>()
  const item = signal<Installed | null>(null)
  const text = signal("")
  const original = signal("")
  const writable = signal(false)
  const mode = signal<"code" | "both" | "preview">("both")
  const saving = signal(false)
  const reading = signal(false)
  const dirty = () => !!item() && text() !== original()
  let revision = ""
  let generation = 0
  let pending: Promise<void> | undefined
  function refresh() {
    if (pending) return pending
    loading.set(true)
    return pending = client.specific("installedSkills", {}).then(rows => {
      if (current()) installed.set(rows)
    }).catch(fail).finally(() => { loading.set(false); pending = undefined })
  }
  async function browse(page: number, term = online().query) {
    const name = tab()
    const store = stores.get(name)
    if (!store) return
    const token = ++store.generation
    store.loading.set(true)
    try {
      const result = await client.specific("browseSkills", { source: name, query: term, page, size: store.size() })
      if (current() && token === store.generation) {
        store.query = term
        store.page.set(result)
      }
    } catch (e) { if (current() && token === store.generation) fail(e) }
    finally { if (token === store.generation) store.loading.set(false) }
  }
  function choose(name: string) {
    search.set("")
    tab.set(name)
    query.set("")
    const store = stores.get(name)
    if (store && !store.loading() && (store.query || !store.page().list.length)) void browse(1, "")
  }
  const selection = (row: Installed): Selection => ({ name: row.name, category: row.category })
  async function perform(row: Installed, command: string) {
    if (action()) return
    const destructive = command === "uninstall" || command === "reset"
    if (destructive && !await confirm(label("base.confirm"), label("hermes." + command + "Confirm", { name: row.name }))) return
    if (!current() || action() || !installed().includes(row)) return
    action.set(true)
    try {
      await client.specific("skillAction", { action: command, selection: selection(row), confirmed: destructive })
      if (!current() || command === "file" || command === "category") return
      const result = { update: "Update", uninstall: "Uninstall", reset: "Reset", enable: "Enabled", disable: "Disabled" }[command]
      if (result) notify("hermes.hermes.skill" + result + "Success")
      await refresh()
    } catch (e) { fail(e) }
    finally { action.set(false) }
  }
  function close() {
    if (saving()) return
    generation++
    reading.set(false)
    item.set(null)
    writable.set(false)
    text.set("")
    original.set("")
  }
  async function view(row: Installed) {
    if (item()) return
    const token = ++generation
    function unavailable(message: string) {
      revision = ""
      writable.set(false)
      text.set(message)
      original.set(message)
    }
    item.set(row)
    reading.set(true)
    try {
      const doc = await client.specific("readSkill", selection(row))
      if (!current() || token !== generation) return
      if (doc.missing) return unavailable("# SKILL.md not found")
      revision = doc.revision
      text.set(doc.text)
      original.set(doc.text)
      writable.set(doc.editable)
    } catch { if (current() && token === generation) unavailable("# Error loading file") }
    finally { if (token === generation) reading.set(false) }
  }
  async function save() {
    const row = item()
    if (!row || !writable() || saving() || !dirty()) return
    saving.set(true)
    const value = text()
    try {
      revision = await client.specific("saveSkill", { selection: selection(row), text: value, revision })
      original.set(value)
      notify("success")
    } catch (e) { fail(e) }
    finally { saving.set(false) }
  }
  async function inspect(name: string) {
    if (action()) return
    action.set(true)
    try {
      const before = tab()
      const value = cache.get(name) ?? await client.specific("inspectSkill", { name })
      if (!current()) return
      cache.set(name, value)
      if (before === tab()) inspected.set(value)
    } catch (e) { fail(e) }
    finally { action.set(false) }
  }
  return { state, installed, loading, action, tab, online, search, query, inspected, item, text, writable, mode,
    saving, reading, dirty, refresh, browse, choose, perform, close, view, save, inspect,
    inUse: () => loading() || action() || saving() || reading() || [...stores.values()].some(s => s.loading()) }
}
