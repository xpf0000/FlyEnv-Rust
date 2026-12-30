import { signal } from "nsh"
import type { ModuleDefinition } from "../../core/AppModules"
import type { MemberAction, MemberState, StartupTarget } from "../../core/Module/StartupTargets"
import type { Draft, Member, Snapshot } from "./Wire"
export type { MemberState } from "../../core/Module/StartupTargets"
export interface Candidate {
  item: Member
  label: string
  path: string
  port?: number
}
interface Storage {
  read(): Promise<Snapshot>
  save(revision: string, draft: Draft, id?: string): Promise<Snapshot>
  remove(revision: string, id: string): Promise<Snapshot>
  setDefault(revision: string, id?: string): Promise<Snapshot>
  reorder(revision: string, ids: string[]): Promise<Snapshot>
}
type Outcome = "started" | "stopped" | "skipped" | "failed" | "not-run" | "invalid"
interface Result {
  id: string
  groupId: string
  outcome: Outcome
  error?: string
}
const message = (error: unknown) => (error instanceof Error ? error.message : String(error))
export function memberKey(item: Member) {
  return JSON.stringify([item.type, item.module, item.versionPath ?? item.projectId])
}
function matches(item: Member, target: StartupTarget) {
  return (
    item.type === target.kind &&
    (target.kind === "service-version"
      ? item.versionPath === target.identity ||
        (!!target.legacyPath && item.versionPath?.replace(/\/+$/, "") === target.legacyPath &&
          item.versionBin === target.bin)
      : item.projectId === target.identity && item.projectPath === target.path)
  )
}

export class GroupModel {
  private snapshot = signal<Snapshot | undefined>(undefined)
  private targets = signal<ReadonlyMap<string, StartupTarget[]>>(new Map())
  private sources = new Map<string, Promise<StartupTarget[]>>()
  private readingDefault = false
  private reading?: Promise<boolean>
  private browsing?: Promise<boolean>
  private active = signal("")
  private locked = signal(false)
  readonly dirty = signal(false)
  readonly loading = signal(false)
  readonly error = signal("")
  readonly results = signal<Result[]>([])
  readonly hasSnapshot = () => this.snapshot() !== undefined
  readonly groups = () => this.snapshot()?.groups ?? []
  readonly defaultId = () => this.snapshot()?.defaultStartupGroupId
  readonly busy = () => this.locked()
  constructor(
    private storage: Storage,
    private modules: () => ModuleDefinition[],
    private current: () => boolean = () => true,
  ) {}
  moduleInfo(id: string) {
    return this.modules().find((module) => module.typeFlag === id)
  }
  private forModule(id: string): Promise<StartupTarget[]> {
    const previous = this.sources.get(id)
    if (previous) return previous
    const owner = this.modules().find((m) => m.typeFlag === id)
    const load = Promise.resolve()
      .then(() => owner?.startupTargets?.() ?? [])
      .then((rows) => {
        if (this.current()) this.targets.update((values) => new Map(values).set(id, rows))
        return rows
      })
      .catch((error) => {
        if (this.current()) this.targets.update((values) => new Map(values).set(id, []))
        throw error
      })
      .finally(() => this.sources.delete(id))
    this.sources.set(id, load)
    return load
  }
  private async prepare(ids: string[]) {
    const loaded = await Promise.allSettled([...new Set(ids)].map((id) => this.forModule(id)))
    const failures = loaded.flatMap((row) =>
      row.status === "rejected" ? [message(row.reason)] : [],
    )
    if (failures.length) throw new Error(failures.join("\n"))
  }
  readonly candidates = (): Candidate[] =>
    [...this.targets()].flatMap(([module, rows]) =>
      rows.filter((target) => target.candidate !== false).map((target) => ({
        label: target.label,
        path: target.path,
        port: target.port,
        item:
          target.kind === "service-version"
            ? {
                type: target.kind,
                id: "",
                module,
                versionPath: target.identity,
                versionBin: target.bin,
              }
            : {
                type: target.kind,
                id: "",
                module,
                projectId: target.identity,
                projectPath: target.path,
              },
      })),
    )
  readonly state = (item: Member): MemberState => {
    if (this.active() === memberKey(item)) return "executing"
    const target = this.targets().get(item.module)?.find((candidate) => matches(item, candidate))
    try {
      return target?.state() ?? "invalid"
    } catch {
      return "invalid"
    }
  }

  load(defaultOnly = false): Promise<boolean> {
    if (this.reading)
      return this.readingDefault && !defaultOnly
        ? this.reading.then((ok) => ok && this.load())
        : this.reading
    this.readingDefault = defaultOnly
    if (this.busy() || !this.current()) return Promise.resolve(false)
    this.loading.set(true)
    this.error.set("")
    this.reading = Promise.resolve()
      .then(() => this.storage.read())
      .then(async (snap) => {
        if (!this.current()) return false
        this.snapshot.set(snap)
        const groups = defaultOnly
          ? snap.groups.filter((g) => g.id === snap.defaultStartupGroupId)
          : snap.groups
        // Scan failures concern individual members. The snapshot still identifies the group
        // and its ordering, so the runner can apply the saved policy to independent members.
        await this.prepare(groups.flatMap((group) => group.items.map((item) => item.module)))
          .catch((error) => this.failed(error))
        return this.current()
      })
      .catch((error) => {
        if (this.current()) this.snapshot.set(undefined)
        return this.failed(error)
      })
      .finally(() => {
        this.reading = undefined
        if (this.current()) this.loading.set(!!this.browsing)
      })
    return this.reading
  }
  loadCandidates(): Promise<boolean> {
    if (this.browsing) return this.browsing
    if (this.busy() || !this.current()) return Promise.resolve(false)
    this.loading.set(true)
    this.error.set("")
    const ids = this.modules()
      .filter((m) => m.startupTargets)
      .map((m) => m.typeFlag)
    this.browsing = this.prepare(ids)
      .then(() => this.current())
      .catch((error) => this.failed(error))
      .finally(() => {
        this.browsing = undefined
        if (this.current()) this.loading.set(!!this.reading)
      })
    return this.browsing
  }
  private failed(error: unknown) {
    if (this.current()) this.error.set(message(error))
    return false
  }
  private async edit(write: (revision: string) => Promise<Snapshot>) {
    const snapshot = this.snapshot()
    if (!this.current() || !snapshot || this.loading() || this.busy()) return false
    this.locked.set(true)
    this.error.set("")
    try {
      const next = await write(snapshot.revision)
      if (!this.current()) return false
      this.snapshot.set(next)
      return true
    } catch (error) {
      return this.failed(error)
    } finally {
      this.locked.set(false)
    }
  }
  save = (draft: Draft, id?: string) => this.edit((rev) => this.storage.save(rev, draft, id))
  remove = (id: string) => this.edit((rev) => this.storage.remove(rev, id))
  setDefault = (id?: string) => this.edit((rev) => this.storage.setDefault(rev, id))
  reorder = (ids: string[]) => this.edit((rev) => this.storage.reorder(rev, ids))
  private async sequence(
    groupId: string,
    items: Member[],
    action: MemberAction,
    keepGoing: boolean,
    interactive: boolean,
  ) {
    const results: Result[] = []
    this.results.set([])
    let failed = false
    for (const item of items) {
      let outcome: Outcome = "not-run"
      let error: string | undefined
      if (this.current() && (!failed || action === "stop" || keepGoing)) {
        try {
          const target = (await this.forModule(item.module)).find((target) => matches(item, target))
          if (!this.current()) break
          if (!target) outcome = "invalid"
          else {
            const state = target.state()
            if (state === "invalid") outcome = "invalid"
            else if (
              state === "executing" ||
              state === (action === "start" ? "running" : "stopped")
            )
              outcome = "skipped"
            else {
              this.active.set(memberKey(item))
              await target.run(action, interactive)
              outcome = action === "start" ? "started" : "stopped"
            }
          }
        } catch (e) {
          failed = true
          outcome = "failed"
          error = message(e)
        } finally {
          this.active.set("")
        }
      }
      results.push({ groupId, id: item.id, outcome, error })
      if (this.current()) this.results.set([...results])
    }
    if (failed)
      this.failed(
        results
          .filter((r) => r.error)
          .map((r) => r.error)
          .join("\n"),
      )
    return !failed && this.current()
  }
  async run(id: string, action: MemberAction, memberId?: string, interactive = true) {
    const group = this.groups().find((g) => g.id === id)
    if (!this.current() || !group || this.loading() || this.busy()) return false
    const items = group.items.filter((item) => memberId === undefined || item.id === memberId)
    if (!items.length) return false
    this.locked.set(true)
    this.error.set("")
    try {
      return await this.sequence(
        id,
        action === "stop" ? items.reverse() : items,
        action,
        !!group.continueOnFailure,
        interactive,
      )
    } finally {
      this.locked.set(false)
    }
  }

  async stopForHide(confirm: () => Promise<boolean>) {
    if (this.busy() || this.dirty() || !(await confirm()) || this.busy() || this.dirty())
      return false
    if (!(await this.load()) || this.busy() || this.dirty()) return false
    this.locked.set(true)
    try {
      const seen = new Set<string>()
      const items = this.groups()
        .flatMap((group) => [...group.items].reverse())
        .filter((item) => {
          const key = memberKey(item)
          if (seen.has(key)) return false
          seen.add(key)
          return true
        })
      if (items.some((i) => this.state(i) === "executing")) return false
      if (!(await this.sequence("", items, "stop", true, true))) return false
      await this.prepare(items.map((i) => i.module))
      return this.current() && !items.some((i) => ["running", "executing"].includes(this.state(i)))
    } catch (error) {
      return this.failed(error)
    } finally {
      this.locked.set(false)
    }
  }
}
