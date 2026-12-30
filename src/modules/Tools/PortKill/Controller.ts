import { signal } from "nsh"
import type { PortRow, PortSnapshot, PortStop } from "../Wire"

interface Runtime {
  query(port: string): Promise<PortSnapshot>
  stop(stop: PortStop, sudo: boolean): Promise<boolean>
  history(value?: string): Promise<string[]>
  success(): void
  empty(): void
  error(error: unknown): void
}

export function portSuggestions(items: string[], query: string) {
  const search = query.toLowerCase()
  return items.filter(item => {
    const value = item.toLowerCase()
    return !search || value.includes(search) || search.includes(value)
  })
}

// The native list is a flat snapshot. Rows and descendants keep the source
// order. Select-all always includes the descendants of collapsed parents.
export function portRows(items: PortRow[], collapsed: number[]) {
  const byPid = new Map(items.map(item => [item.pid, item]))
  const family = new Map<number, PortRow[]>()
  const roots: PortRow[] = []
  for (const row of byPid.values()) {
    if (!byPid.has(row.ppid)) roots.push(row)
    else {
      const group = family.get(row.ppid) ?? []
      group.push(row)
      family.set(row.ppid, group)
    }
  }
  const pending = roots.reverse().map(item => ({ item, depth: 0 }))
  const rows: { item: PortRow; depth: number; branch: boolean }[] = []
  const hidden = new Set(collapsed)
  while (pending.length) {
    const { item, depth } = pending.pop()!
    const children = family.get(item.pid)
    rows.push({ item, depth, branch: !!children })
    if (children && !hidden.has(item.pid)) {
      for (let i = children.length - 1; i >= 0; i--) pending.push({ item: children[i], depth: depth + 1 })
    }
  }
  return rows
}

// Element Plus tree selection propagates down and then resolves the parents
// bottom-up. Half-selected parents stay out of the emitted selection.
export function selectProcesses(rows: PortRow[], previous: number[], pid: number | null, check: boolean) {
  const ordered = portRows(rows, [])
  const selected = new Set(previous)
  const mixed = new Set<number>()
  const family = new Map<number, number[]>()
  let depth = -1
  for (const {item, depth: level} of ordered) {
    if (depth >= level) depth = -1
    if (item.pid === pid) depth = level
    if (pid === null || depth >= 0) {
      if (check) selected.add(item.pid)
      else selected.delete(item.pid)
    }
    const children = family.get(item.ppid) ?? []
    children.push(item.pid)
    family.set(item.ppid, children)
  }
  for (const {item} of ordered.reverse()) {
    const children = family.get(item.pid)
    if (!children) continue
    if (children.every(id => selected.has(id))) selected.add(item.pid)
    else {
      selected.delete(item.pid)
      if (children.some(id => selected.has(id) || mixed.has(id))) mixed.add(item.pid)
    }
  }
  return { selected: [...selected], mixed: [...mixed] }
}

export function createPortController(runtime: Runtime) {
  const querying = signal(false)
  const killing = signal(false)
  const last = signal("")
  const error = signal("")
  const history = signal<string[]>([])
  const rows = signal<PortRow[]>([])
  const hasRows = signal(false)
  const selected = signal<number[]>([])
  const mixed = signal<number[]>([])
  const collapsed = signal<number[]>([])
  function enter() {
    // The original component remounts with default-expand-all and a fresh selection.
    collapsed.set([])
    selected.set([])
    mixed.set([])
  }
  function select(pid: number | null, check: boolean) {
    const state = selectProcesses(rows(), selected(), pid, check)
    selected.set(state.selected)
    mixed.set(state.mixed)
  }
  let snapshot = 0
  let revision = 0
  let query: Promise<void> | undefined
  let stopping: Promise<void> | undefined
  let writing: Promise<unknown> | undefined
  let initialized = false

  function init() {
    if (initialized) return
    initialized = true
    writing = runtime.history().then(data => {
      const local = history()
      history.set([...new Set([...local, ...data])].slice(0, 10))
    }).catch(() => {})
  }
  function remember(value: string) {
    history.set([value, ...history().filter(v => v !== value)].slice(0, 10))
    // History persistence is independent of querying / stopping processes.
    writing = Promise.resolve(writing).then(() => runtime.history(value)).catch(() => {})
  }
  function publish(id = 0, processes: PortRow[] = []) {
    snapshot = id
    enter()
    const pids = new Set(processes.map(p => p.pid))
    hasRows.set(processes.some(p => !pids.has(p.ppid)))
    rows.set(processes)
  }
  function report(reason: unknown) {
    error.set(reason instanceof Error ? reason.message : String(reason))
    runtime.error(reason)
  }
  async function read() {
    let completed = -1
    while (completed !== revision) {
      const port = last()
      if (!port) return
      completed = revision
      try {
        const result = await runtime.query(port)
        if (completed !== revision) continue
        if (!Array.isArray(result?.rows) || !Number.isInteger(result.id) || result.id <= 0)
          throw Error("Invalid process query response")
        const distinct = new Map<number, PortRow>()
        for (const process of result.rows) if (!distinct.has(process.pid)) distinct.set(process.pid, process)
        error.set("")
        publish(result.id, [...distinct.values()])
        if (!distinct.size) runtime.empty()
      } catch (reason) {
        if (completed !== revision) continue
        publish()
        report(reason)
      }
    }
  }
  function search(port: string, save = true): Promise<void> {
    if (port && save) remember(port)
    if (!query || port !== last()) revision++
    last.set(port)
    if (!port) {
      error.set("")
      publish()
    }
    if (query) return query
    if (!port) return Promise.resolve()
    querying.set(true)
    query = read().finally(() => { querying.set(false); query = undefined })
    return query
  }
  function selection(all: boolean, sudo: boolean) {
    const pids = [...new Set(all ? rows().map(row => row.pid) : selected())]
    const stop = { id: snapshot, pids, confirmed: true }
    // Capture the selection before asking. Only the affirmative action calls this closure.
    return function confirmed() {
      if (stopping) return stopping
      if (!pids.length) return Promise.resolve()
      killing.set(true)
      error.set("")
      stopping = Promise.resolve().then(() => runtime.stop(stop, sudo)).then(async result => {
        if (result !== true) throw Error("Invalid process stop response")
        runtime.success()
        revision++
        await search(last(), false)
      }).catch(report).finally(() => { killing.set(false); stopping = undefined })
      return stopping
    }
  }
  return { init, enter, hasRows, search, selection, querying, killing, last, history, rows, selected, select, mixed, collapsed, error }
}

export type PortController = ReturnType<typeof createPortController>
