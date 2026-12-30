import { signal } from "nsh"
import { ProcessRuns, type ProcessAction, type ProcessRunProvider } from "../../core/Module/ProcessRuns"
import type { LanguageProject, ProjectList } from "./Wire"

export class ProjectRuns extends ProcessRuns {
  private readonly dispatching = signal<ReadonlySet<string>>(new Set())
  busy = (id: string) => !!this.pending(id) || this.dispatching().has(id)
  anyDispatch = () => this.dispatching().size > 0

  constructor(
    provider: ProcessRunProvider,
    current: () => boolean,
    private report: (error: string) => void,
    private dispatch?: (id: string, revision: string) => Promise<boolean>,
    private readonly deduplicateStoppedOnly = false,
  ) {
    const start: ProcessRunProvider["start"] = async (id, path) => {
      const result = await provider.start(id, path)
      if (result.state === "running" && (result.error || !Number.isSafeInteger(result.pid) || (result.pid ?? 0) < 1))
        throw new Error(result.error || "Invalid project PID")
      return result
    }
    const stop: ProcessRunProvider["stop"] = async (id, path) => {
      const result = await provider.stop(id, path)
      if (!current() || result.state !== "stopped" || result.pid != null || result.error)
        throw new Error(result.error || "Project did not stop")
      return result
    }
    super({
      statuses: () => provider.statuses(),
      start,
      stop,
      restart: async (id, path) => {
        await stop(id, path)
        return start(id, path)
      },
    }, current)
  }

  // Terminal dispatch can also register a PHP service with a verified PID.
  async terminal(id: string, revision: string) {
    if (!this.dispatch || !this.current() || !this.ready() || this.busy(id) || this.owned(id)) return
    this.dispatching.update(all => new Set(all).add(id))
    try {
      let sent
      try {
        sent = await this.dispatch(id, revision)
      } catch (error) {
        // A verified launch can still report a PID backup cleanup failure.
        if (this.current()) await this.refreshAfterAction()
        throw error
      }
      if (!sent || !this.current()) return
      if (!await this.refreshAfterAction()) throw new Error(this.error())
      return this.current() && sent
    } finally {
      this.dispatching.update(all => {
        const next = new Set(all)
        next.delete(id)
        return next
      })
    }
  }

  async terminalAfterSave(project: LanguageProject, saved: ProjectList) {
    const id = saved.terminalRestart
    if (!id || !saved.revision || !project.isSudo || !project.isService || id !== project.id ||
      !saved.items.some(row => row.id === id && row.isService && row.isSudo) || !this.current()) return
    // Commit stopped the previous owner. Discard any pre-save status read before
    // the usual terminal dispatch revalidates the saved revision and project.
    if (!await this.refreshAfterAction()) {
      if (this.current()) throw new Error(this.error())
      return
    }
    if (!this.current()) return
    if (this.owned(id)) return this.state(id)?.state === "running" ? "running" : undefined
    if (await this.terminal(id, saved.revision))
      return this.owned(id) ? "running" : "dispatched"
  }

  override run(id: string, action: ProcessAction, path?: string) {
    if (this.dispatching().has(id)) return Promise.resolve(false)
    return super.run(id, action, path)
  }

  async runFromRow(id: string, action: ProcessAction, path: string, success: () => void) {
    const ok = await this.run(id, action, path)
    if (!this.current()) return
    if (ok) success()
    else this.report(this.rowError(id) || path)
  }

  toggleGroup(items: LanguageProject[], terminalStart?: (item: LanguageProject) => Promise<void>) {
    const stopping = items.some(item => item.isService && this.owned(item.id))
    return this.runGroup(items, stopping ? "stop" : "start", terminalStart)
  }
  async runGroup(items: LanguageProject[], action: "start" | "stop", terminalStart?: (item: LanguageProject) => Promise<void>) {
    if (this.groupBusy() || this.anyDispatch() || !this.current()) return false
    const services = items.filter((item) => item.isService)
    const stopping = action === "stop"
    // LanguageProjects/ASide.vue collects ports while dispatching stopped
    // rows. Existing owners do not enter that set, even for an explicit start.
    const seen = new Set(this.deduplicateStoppedOnly ? [] :
      services.filter(item => item.projectPort > 0 && this.owned(item.id)).map(item => item.projectPort))
    const targets = services.filter((item) => {
      if (stopping) return this.owned(item.id)
      if (this.owned(item.id) || seen.has(item.projectPort)) return false
      // Zero is the wire fallback for distinct unreadable legacy values.
      if (item.projectPort > 0) seen.add(item.projectPort)
      return true
    })
    const results = await Promise.allSettled(targets.map(async (item) => {
      if (!stopping && terminalStart && item.isSudo) return terminalStart(item)
      if (!await this.run(item.id, action, item.path))
        throw new Error(this.rowError(item.id) || item.path)
    }))
    if (!this.current()) return false
    const failed = results.find(result => result.status === "rejected")
    if (!failed) return true
    if (terminalStart) throw failed.reason
    this.report(failed.reason instanceof Error ? failed.reason.message : String(failed.reason))
    return false
  }
}
