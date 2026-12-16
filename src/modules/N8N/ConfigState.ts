import { signal } from "nsh"
import { DocumentController, type DocumentProvider } from "../../core/Module/DocumentController"

// Config.vue at c39c72d. Order, defaults and quoting all affect the common editor.
const settings = [
  ["N8N_PORT", "5678"],
  ["N8N_HOST", "localhost"],
  ["N8N_PROTOCOL", "http"],
  ["N8N_PATH", "/"],
  ["DB_TYPE", "sqlite"],
  ["N8N_USER_FOLDER", "", true],
  ["N8N_ENCRYPTION_KEY", "", true],
  ["WEBHOOK_URL", "", true],
  ["N8N_LOG_LEVEL", "info"],
  ["N8N_LOG_OUTPUT", "console"],
  ["EXECUTIONS_PROCESS", "main"],
  ["EXECUTIONS_MODE", "regular"],
  ["N8N_METRICS", "false"],
] as const

type Name = typeof settings[number][0]
interface Row {
  name: Name
  value: string
  enabled: boolean
}

function assignment(line: string) {
  return /^\s*(#\s*)?([A-Za-z_]\w*)\s*=(.*)$/.exec(line)
}

export function readSettings(text: string): Row[] {
  const values = new Map<string, string>()
  for (const line of text.split(/\r?\n/)) {
    const parts = assignment(line)
    if (parts && !parts[1] && !values.has(parts[2])) values.set(parts[2], parts[3].trim())
  }
  return settings.map(([name, initial, quoted]) => {
    let value = values.get(name) ?? initial
    if (quoted && value.length >= 2 && (value[0] === '"' || value[0] === "'") && value.endsWith(value[0]))
      value = value.slice(1, -1)
    return { name, value, enabled: values.has(name) }
  })
}

// Limit edits to changed keys. Anchoring at '=' protects N8N_PORT_* and using
// values as plain text preserves literal $ sequences, embedded quotes and '='.
function patch(text: string, changed: Map<Name, Row>) {
  let lines = text.replace(/\r\n?/g, "\n").split("\n")
  for (const [key, , quoted] of settings) {
    const row = changed.get(key)
    if (!row) continue
    const value = row.value.trim()
    const next = key + "=" + (quoted ? '"' + value + '"' : value)
    let found = false
    lines = lines.flatMap(line => {
      if (assignment(line)?.[2] !== key) return [line]
      found = true
      return row.enabled ? [next] : []
    })
    if (row.enabled && !found) lines.unshift(next)
  }
  return lines.join("\n")
}

export class ConfigDocument extends DocumentController {
  readonly rows = signal<Row[]>([])
  readonly pending = signal(false)
  private changes = new Map<Name, Row>()
  private session?: object
  private source = ""
  private timer?: ReturnType<typeof setTimeout>

  constructor(provider: DocumentProvider) {
    super(provider)
    const dirty = this.dirty
    this.dirty = () => this.pending() || dirty()
  }

  override replaceDraft(text: string) {
    this.cancel()
    super.replaceDraft(text)
  }

  override async load() {
    this.flush()
    await super.load()
  }

  sync() {
    if (this.session === this.editSession() && this.source === this.draft()) return
    this.cancel()
    this.session = this.editSession()
    this.source = this.draft()
    this.rows.set(readSettings(this.source))
  }

  update(name: Name, change: Partial<Pick<Row, "value" | "enabled">>) {
    if (this.loading() || this.saving() || !this.file() || this.session !== this.editSession()) return
    const previous = this.rows().find(row => row.name === name)
    if (!previous || (!previous.enabled && change.value !== undefined)) return
    const next = { ...previous, ...change }
    if (/[\r\n\0]/.test(next.value)) return
    this.rows.set(this.rows().map(row => row.name === name ? next : row))
    this.changes.set(name, next)
    this.pending.set(true)
    clearTimeout(this.timer)
    this.timer = setTimeout(() => this.flush(), 500)
  }

  cancel() {
    clearTimeout(this.timer)
    this.timer = undefined
    this.changes.clear()
    this.pending.set(false)
  }

  flush() {
    if (!this.pending()) return
    if (this.session !== this.editSession() || this.source !== this.draft()) return this.sync()
    this.source = patch(this.source, this.changes)
    this.draft.set(this.source)
    this.cancel()
  }

  override async save() {
    this.flush()
    await super.save()
  }
}

interface ResetActions {
  active(): boolean
  target(): Promise<string>
  confirm(path: string): Promise<boolean>
  remove(target: string): Promise<boolean>
}

export async function resetDatabase(actions: ResetActions) {
  const target = await actions.target()
  if (!actions.active()) return false
  const data = JSON.parse(target)
  if (typeof data?.path !== "string" || !data.path.startsWith("/") || !data.identity) throw new Error()
  if (!await actions.confirm(data.path) || !actions.active()) return false
  if (!await actions.remove(target)) throw new Error()
  return true
}
