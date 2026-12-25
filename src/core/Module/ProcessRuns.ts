import { signal } from "nsh"
import type { Service } from "../../bridge"

export type ProcessRunState = Omit<Service, "bin"> & { id: string }
export type ProcessAction = "start" | "stop" | "restart"

export interface ProcessRunProvider {
  statuses(): Promise<ProcessRunState[]>
  start(id: string, expectedPath?: string): Promise<ProcessRunState>
  stop(id: string, expectedPath?: string): Promise<ProcessRunState>
  restart?(id: string, expectedPath?: string): Promise<ProcessRunState>
}

export class ProcessRuns {
  private states = signal<ReadonlyMap<string, ProcessRunState>>(new Map())
  private actions = signal<ReadonlyMap<string, ProcessAction>>(new Map())
  private rowErrors = signal<ReadonlyMap<string, string>>(new Map())
  private changes = new Map<string, number>()
  private flight?: Promise<boolean>
  private followup?: Promise<boolean>
  readonly ready = signal(false)
  readonly reading = signal(false)
  readonly error = signal("")

  constructor(
    private provider: ProcessRunProvider,
    protected current: () => boolean,
  ) {}

  items = () => Array.from(this.states().values())
  state = (id: string) => this.states().get(id)
  pending = (id: string) => this.actions().get(id)
  rowError = (id: string) => this.rowErrors().get(id) || this.state(id)?.error
  owned = (id: string) => {
    const item = this.state(id)
    return !!item && (!!item.pid || ["running", "starting", "stopping"].includes(item.state))
  }
  inUse = () => this.actions().size > 0 || this.items().some(item => this.owned(item.id))
  groupBusy = () =>
    this.actions().size > 0 ||
    this.items().some((item) => item.state === "starting" || item.state === "stopping")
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
        const next = new Map(states.map(item => [item.id, item]))
        for (const [id, previous] of this.states()) {
          const changed = this.changes.get(id) !== before.get(id)
          const observed = next.get(id)
          if (this.pending(id) || changed || (observed && observed.generation < previous.generation))
            next.set(id, previous)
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

  protected refreshAfterAction() {
    if (!this.flight) return this.refresh()
    return (this.followup ??= this.flight.then(() => {
      this.followup = undefined
      return this.refresh()
    }))
  }

  async run(id: string, action: ProcessAction, expectedPath?: string): Promise<boolean> {
    const perform = this.provider[action]
    if (!perform || !this.current() || this.pending(id) || (action !== "stop" && !this.ready())) return false
    this.bump(id)
    this.actions.update((all) => new Map(all).set(id, action))
    this.rowErrors.update((all) => new Map(all).set(id, ""))
    try {
      const item = await perform.call(this.provider, id, expectedPath)
      if (!this.current()) return false
      this.states.update((all) => new Map(all).set(id, item))
      const succeeded =
        action !== "stop" ? item.state === "running" && !!item.pid : item.state === "stopped"
      if (!succeeded && item.error) {
        const error = item.error
        this.rowErrors.update((all) => new Map(all).set(id, error))
      }
      return succeeded
    } catch (error) {
      if (this.current())
        this.rowErrors.update((all) => new Map(all).set(id, error instanceof Error ? error.message : String(error)))
      return false
    } finally {
      if (this.current()) {
        this.bump(id)
        this.actions.update((all) => {
          const next = new Map(all)
          next.delete(id)
          return next
        })
        void this.refreshAfterAction()
      }
    }
  }
}
