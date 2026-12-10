import { signal } from "nsh"
import type { LanguageProject, ProjectRunState } from "./Wire"

export interface ProjectRunProvider {
  statuses(): Promise<ProjectRunState[]>
  start(id: string, expectedPath?: string): Promise<ProjectRunState>
  stop(id: string, expectedPath?: string): Promise<ProjectRunState>
}

export class ProjectRuns {
  private states = signal<Readonly<Record<string, ProjectRunState>>>({})
  private actions = signal<Readonly<Record<string, "start" | "stop">>>({})
  private rowErrors = signal<Readonly<Record<string, string>>>({})
  private changes = new Map<string, number>()
  private flight?: Promise<boolean>
  private followup?: Promise<boolean>
  readonly ready = signal(false)
  readonly reading = signal(false)
  readonly error = signal("")

  constructor(
    private provider: ProjectRunProvider,
    private current: () => boolean,
    private report: (error: string) => void,
  ) {}

  state = (id: string) => this.states()[id]
  pending = (id: string) => this.actions()[id]
  rowError = (id: string) => this.rowErrors()[id] || this.state(id)?.error
  owned = (id: string) => {
    const item = this.state(id)
    return !!item && (!!item.pid || ["running", "starting", "stopping"].includes(item.state))
  }
  inUse = () => Object.keys(this.actions()).length > 0 || Object.keys(this.states()).some(this.owned)
  groupBusy = () =>
    Object.keys(this.actions()).length > 0 ||
    Object.values(this.states()).some((item) => item.state === "starting" || item.state === "stopping")
  private bump(id: string) {
    this.changes.set(id, (this.changes.get(id) ?? 0) + 1)
  }

  refresh = (): Promise<boolean> => {
    if (!this.current()) return Promise.resolve(false)
    if (this.flight) return this.flight
    this.reading.set(true)
    const before = new Map(this.changes)
    this.flight = this.provider
      .statuses()
      .then((states) => {
        if (!this.current()) return false
        const next: Record<string, ProjectRunState> = {}
        for (const item of states) next[item.id] = item
        for (const [id, previous] of Object.entries(this.states())) {
          const changed = this.changes.get(id) !== before.get(id)
          if (this.pending(id) || changed || (next[id] && next[id]!.generation < previous.generation))
            next[id] = previous
        }
        this.states.set(next)
        this.ready.set(true)
        this.error.set("")
        return true
      })
      .catch((error) => {
        if (this.current()) {
          this.ready.set(false)
          this.error.set(error instanceof Error ? error.message : String(error))
        }
        return false
      })
      .finally(() => {
        this.flight = undefined
        if (this.current()) this.reading.set(false)
      })
    return this.flight
  }

  private refreshAfterAction() {
    if (!this.flight) return this.refresh()
    return (this.followup ??= this.flight.then(() => {
      this.followup = undefined
      return this.refresh()
    }))
  }

  async run(id: string, action: "start" | "stop", expectedPath?: string): Promise<boolean> {
    if (!this.current() || this.pending(id) || (action === "start" && !this.ready())) return false
    this.bump(id)
    this.actions.update((all) => ({ ...all, [id]: action }))
    this.rowErrors.update((all) => ({ ...all, [id]: "" }))
    try {
      const item = await this.provider[action](id, expectedPath)
      if (!this.current()) return false
      this.states.update((all) => ({ ...all, [id]: item }))
      const succeeded =
        action === "start" ? item.state === "running" && !!item.pid : item.state === "stopped"
      if (!succeeded && item.error) this.rowErrors.update((all) => ({ ...all, [id]: item.error! }))
      return succeeded
    } catch (error) {
      if (this.current())
        this.rowErrors.update((all) => ({
          ...all,
          [id]: error instanceof Error ? error.message : String(error),
        }))
      return false
    } finally {
      if (this.current()) {
        this.bump(id)
        this.actions.update((all) => {
          const next = { ...all }
          delete next[id]
          return next
        })
        void this.refreshAfterAction()
      }
    }
  }

  toggleGroup(items: LanguageProject[]) {
    const stopping = items.some(item => item.isService && this.owned(item.id))
    return this.runGroup(items, stopping ? "stop" : "start")
  }
  async runGroup(items: LanguageProject[], action: "start" | "stop") {
    if (this.groupBusy() || !this.current()) return false
    const services = items.filter((item) => item.isService)
    const stopping = action === "stop"
    const seen = new Set(services.filter(item => this.owned(item.id)).map(item => item.projectPort))
    const targets = services.filter((item) => {
      if (stopping) return this.owned(item.id)
      if (this.owned(item.id) || seen.has(item.projectPort)) return false
      seen.add(item.projectPort)
      return true
    })
    const results = await Promise.all(
      targets.map((item) => this.run(item.id, stopping ? "stop" : "start")),
    )
    if (this.current()) {
      const errors = targets.flatMap((item, i) =>
        results[i] ? [] : [this.rowError(item.id) || item.path],
      )
      if (errors.length) this.report(errors.join("\n"))
      return !errors.length
    }
    return false
  }
}
