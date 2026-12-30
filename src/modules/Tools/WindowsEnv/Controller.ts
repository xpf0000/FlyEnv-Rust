import { computed, signal } from "nsh"
import type { EnvPathEntry, EnvPathListing, EnvPathUpdate } from "../Wire"

interface Runtime {
  list(): Promise<EnvPathListing>
  update(input: EnvPathUpdate): Promise<boolean>
  check(path: string): Promise<string>
  open(path: string): Promise<boolean>
  properties(): Promise<boolean>
  choose(): Promise<string | undefined | null>
  copy(value: string): void
  error(problem: unknown): void
  invalid(): void
  conflict(): void
}

export function protectedEntry(value: string) {
  const path = value.toLowerCase()
  return path === "%systemroot%" || path === "%systemroot%\\system32"
}

export function createEnvironment(runtime: Runtime) {
  const entries = signal<EnvPathEntry[]>([])
  const snapshot = signal<EnvPathListing>({list: [], rawPath: ""})
  const reading = signal(false)
  const writing = signal(false)
  const editing = signal<{index: number; path: string} | null>(null)
  const checking = signal(false)
  const busy = computed(() => reading() || writing())
  const dirty = computed(() => {
    const saved = snapshot().list
    return saved.length !== entries().length || entries().some((row, i) =>
      row.error !== saved[i].error || row.raw !== saved[i].raw || row.path !== saved[i].path)
  })
  let disposed = false
  let checkId = 0
  let read: Promise<void> | undefined
  let write: Promise<void> | undefined
  function load() {
    if (read) return read
    if (disposed) return Promise.resolve()
    reading.set(true)
    read = Promise.resolve().then(() => runtime.list()).then(data => {
      if (disposed) return
      if (typeof data?.rawPath !== "string" || !Array.isArray(data.list) ||
          data.list.some(row => typeof row?.path !== "string" || typeof row.raw !== "string" ||
            typeof row.error !== "boolean")) throw Error("Fail")
      snapshot.set(data)
      entries.set(data.list.slice())
    }).catch(error => {
      if (!disposed) runtime.error(error)
    }).finally(() => {read = undefined; reading.set(false)})
    return read
  }
  function save() {
    if (write) return write
    if (disposed || !dirty() || busy()) return Promise.resolve()
    const data = {paths: entries().map(item => item.path), expectedPath: snapshot().rawPath}
    writing.set(true)
    write = Promise.resolve().then(() => runtime.update(data)).then(async result => {
      if (result !== true) throw Error("Fail")
      if (!disposed) await load()
    }).catch(async error => {
      if (disposed) return
      if (String(error instanceof Error ? error.message : error).includes("system_path_changed")) {
        const reload = load()
        runtime.conflict()
        await reload
      } else runtime.error(error)
    }).finally(() => {write = undefined; writing.set(false)})
    return write
  }
  function move(index: number, direction: number) {
    const target = index + direction
    if (busy() || !entries()[index] || !entries()[target]) return
    const next = entries().slice()
    next.splice(target, 0, ...next.splice(index, 1))
    entries.set(next)
  }
  function remove(index: number) {
    if (busy() || !entries()[index] || protectedEntry(entries()[index].path)) return
    entries.set(entries().filter((_, i) => i !== index))
  }
  function edit(index: number) {
    if (disposed || busy() || (index >= 0 && !entries()[index])) return
    checkId++
    checking.set(false)
    editing.set({index, path: entries()[index]?.path ?? ""})
  }
  function change(path: string) {
    const current = editing()
    if (current) editing.set({...current, path})
  }
  function cancelEdit() {
    checkId++
    checking.set(false)
    editing.set(null)
  }
  async function submit() {
    const current = editing()
    if (!current || checking() || busy()) return
    const id = ++checkId
    checking.set(true)
    try {
      const raw = await runtime.check(current.path)
      if (disposed || editing() !== current) return
      if (!raw) throw Error()
      const next = entries().slice()
      const row = {path: current.path, raw, error:false}
      if (current.index < 0) next.unshift(row)
      else next.splice(current.index, 1, row)
      entries.set(next)
      cancelEdit()
    } catch {
      if (!disposed && editing() === current) runtime.invalid()
    } finally { if (!disposed && id === checkId) checking.set(false) }
  }
  async function choose() {
    const current = editing()
    if (!current) return
    try {
      const folder = await runtime.choose()
      if (folder && !disposed && current === editing()) change(folder)
    } catch (error) { if (!disposed && current === editing()) runtime.error(error) }
  }
  async function visit(value: string, actual: boolean) {
    const target = actual ? "echo " + value : value
    try {
      if ((actual || !await runtime.open(target)) && !disposed) runtime.copy(target)
    } catch (error) { if (!disposed) runtime.error(error) }
  }
  return {
    entries, dirty, busy, reading, writing, checking, editing, save, edit, change, choose,
    cancelEdit, submit, remove, move, visit,
    refresh: () => write ?? load(),
    properties: () => runtime.properties().catch(runtime.error),
    cancel() { if (!busy()) entries.set(snapshot().list.slice()) },
    dispose() { disposed = true; cancelEdit() },
  }
}
export type Environment = ReturnType<typeof createEnvironment>
