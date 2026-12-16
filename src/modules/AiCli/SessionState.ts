import { signal } from "nsh"
import { notify } from "../../core/Notification"
import type { AiCliId } from "./Catalog"
import type { Deleted, Launch, Session } from "./Wire"

type SessionApi = {
  current(): boolean
  list(): Promise<Session[]>
  remove(ids: string[]): Promise<Deleted>
  launch(request: Launch): Promise<void>
}

// Each CLI owns one setup.ts equivalent. A remounted Sessions page attaches to
// the current list request. Selection and disclosure belong to the page instead.
export function createSessions(id: AiCliId, api: SessionApi) {
  const rows = signal<Session[]>([])
  const loading = signal(false)
  const deleting = signal(false)
  const starting = signal(new Set<string>())
  let pending: Promise<boolean> | undefined
  let revision = 0
  let disposed = false
  const current = () => !disposed && api.current()
  const failed = () => notify("operationFailed", undefined, true)

  function refresh(): Promise<boolean> {
    if (!current()) return Promise.resolve(false)
    if (pending) return pending
    const turn = revision
    loading.set(true)
    pending = Promise.resolve().then(() => current() ? api.list() : []).then(next => {
      if (!current() || turn !== revision) return false
      rows.set(next)
      return true
    }, () => {
      if (current() && turn === revision) failed()
      return false
    }).finally(() => {
      pending = undefined
      if (current()) loading.set(false)
    })
    return pending
  }

  async function remove(ids: string[]) {
    const targets = new Set(ids)
    if (!targets.size || deleting() || !current()) return
    deleting.set(true)
    try {
      const { deletedIds, failedIds, cleanupFailedIds } = await api.remove([...targets])
      if (!current()) return
      const removed = new Set(deletedIds.filter(value => targets.has(value)))
      if (removed.size) {
        // An older filesystem snapshot must never restore a committed delete.
        ++revision
        rows.set(rows().filter(row => !removed.has(row.id)))
        if (cleanupFailedIds.length) notify("aiSessions.incomplete", undefined, true)
        else notify("aiSessions.deleted")
      }
      if (failedIds.length || removed.size !== targets.size) failed()
      if (removed.size) {
        if (pending) await pending
        await refresh()
      }
    } catch {
      if (current()) failed()
    } finally {
      if (current()) deleting.set(false)
    }
  }

  // Starting and continuing are mutually exclusive for a directory. A row
  // resume identifies a specific session. Export hands over to Kimi's PTY.
  function identity(request: Launch) {
    return request.mode === "new" || request.mode === "last"
      ? "dir:" + request.workDir : request.mode + ":" + request.id
  }
  const opening = (workDir: string) => starting().has("dir:" + workDir)
  async function launch(request: Launch) {
    const key = identity(request)
    if (!current() || starting().has(key) || (request.mode === "export" && id !== "kimi")) return
    starting.set(new Set(starting()).add(key))
    try {
      await api.launch(request)
      if (current() && request.mode !== "export") {
        notify(request.mode === "new" ? "aiSessions.run" : "aiSessions.resumed")
      }
    } catch {
      if (current()) failed()
    } finally {
      if (current()) {
        const next = new Set(starting())
        next.delete(key)
        starting.set(next)
      }
    }
  }

  return {
    id, rows, loading, deleting, opening, launch, refresh, remove,
    inUse: () => loading() || deleting() || starting().size > 0,
    dispose() {
      disposed = true
      rows.set([])
      starting.set(new Set())
      loading.set(false)
      deleting.set(false)
    },
  }
}

export type SessionModel = ReturnType<typeof createSessions>

export type SessionGroup = { workDir: string; rows: Session[] }
export function sessionGroups(rows: Session[], search: string): SessionGroup[] {
  const keyword = search.toLowerCase()
  const groups = new Map<string, SessionGroup>()
  for (const row of rows) {
    const workDir = row.workDir
    let group = groups.get(workDir)
    if (!group) {
      group = { workDir, rows: [] }
      groups.set(workDir, group)
    }
    // Filtering is applied inside the already ordered directory groups.
    if (!keyword || [row.title, row.id, row.workDir, row.lastPrompt].some(
      field => field.toLowerCase().includes(keyword))) group.rows.push(row)
  }
  return [...groups.values()].filter(group => group.rows.length)
}

export function setSelection(selected: Set<string>, ids: string[], checked: boolean) {
  const next = new Set(selected)
  for (const id of ids) {
    if (checked) next.add(id)
    else next.delete(id)
  }
  return next
}
