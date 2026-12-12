import { signal } from "nsh"
import { ProcessRuns, type ProcessAction, type ProcessRunProvider } from "../../core/Module/ProcessRuns"
import type { LanguageProject } from "./Wire"

export class ProjectRuns extends ProcessRuns {
  private readonly dispatching = signal<ReadonlySet<string>>(new Set())
  busy = (id: string) => !!this.pending(id) || this.dispatching().has(id)
  anyDispatch = () => this.dispatching().size > 0

  constructor(
    provider: ProcessRunProvider,
    current: () => boolean,
    private report: (error: string) => void,
    private dispatch?: (id: string, revision: string) => Promise<boolean>,
  ) {
    super({
      statuses: () => provider.statuses(),
      start: (id, path) => provider.start(id, path),
      stop: (id, path) => provider.stop(id, path),
      restart: async (id, path) => {
        const stopped = await provider.stop(id, path)
        if (!current() || stopped.state !== "stopped" || stopped.pid || stopped.error)
          throw new Error(stopped.error || "Project did not stop")
        return provider.start(id, path)
      },
    }, current)
  }

  // Terminal.app owns the launched command. Only its dispatch is pending here.
  async terminal(id: string, revision: string) {
    if (!this.dispatch || !this.current() || !this.ready() || this.busy(id) || this.owned(id)) return
    this.dispatching.update(all => new Set(all).add(id))
    try {
      const sent = await this.dispatch(id, revision)
      return this.current() && sent
    } finally {
      this.dispatching.update(all => {
        const next = new Set(all)
        next.delete(id)
        return next
      })
    }
  }

  override run(id: string, action: ProcessAction, path?: string) {
    if (this.dispatching().has(id)) return Promise.resolve(false)
    return super.run(id, action, path)
  }

  toggleGroup(items: LanguageProject[]) {
    const stopping = items.some(item => item.isService && this.owned(item.id))
    return this.runGroup(items, stopping ? "stop" : "start")
  }
  async runGroup(items: LanguageProject[], action: "start" | "stop") {
    if (this.groupBusy() || this.anyDispatch() || !this.current()) return false
    const services = items.filter((item) => item.isService)
    const stopping = action === "stop"
    const seen = new Set(services.filter(item => item.projectPort > 0 && this.owned(item.id)).map(item => item.projectPort))
    const targets = services.filter((item) => {
      if (stopping) return this.owned(item.id)
      if (this.owned(item.id) || seen.has(item.projectPort)) return false
      if (item.projectPort > 0) seen.add(item.projectPort)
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
