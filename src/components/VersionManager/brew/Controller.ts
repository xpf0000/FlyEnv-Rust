import { signal } from "nsh"
import type { TerminalSessions } from "../../Terminal/Sessions"
import type { TerminalRequest } from "../../Terminal/Provider"
import type { PackageCommand } from "../Provider"

export type PackageAction = Exclude<PackageCommand, "shell">
export type PackageResult =
  | { outcome: "succeeded" | "failed" | "partial"; code: number; refreshErrors: string[] }
  | { outcome: "openFailed"; error: string }

interface Dependencies {
  sessions: TerminalSessions
  request: (action: PackageAction) => TerminalRequest
  confirm: (command: string) => Promise<boolean>
  refresh: ReadonlyArray<{ name: string; run: () => Promise<boolean> }>
  complete: (result: PackageResult) => void
  busy: () => void
}

interface Job {
  target: TerminalRequest
  finishing: boolean
}

/** One module's package operations survive leaving its page. TerminalSessions owns PTY attachment. */
export class HomebrewController {
  readonly result = signal<PackageResult | null>(null)
  private readonly jobs = new Map<PackageAction, Job>()
  private active = true

  constructor(private readonly deps: Dependencies) {}

  pending() {
    return this.jobs.size > 0
  }

  activate() {
    this.active = true
  }
  dispose() {
    this.active = false
    this.jobs.clear()
  }

  async run(action: PackageCommand) {
    if (!this.active) return
    const { sessions } = this.deps
    if (action === "shell") {
      sessions.show(sessions.shell)
      return
    }
    const source = this.deps.request(action)
    const existing = sessions.known().find(({ target }) => target.key === source.key)
    if (existing) {
      sessions.show(existing.target, true)
      return
    }
    if (this.jobs.has(action)) return
    if (action !== "version" && (this.jobs.has("install") || this.jobs.has("uninstall"))) {
      this.deps.busy()
      return
    }
    const job: Job = { target: source, finishing: false }
    this.jobs.set(action, job)
    try {
      if (action !== "version" && !(await this.deps.confirm(source.title()))) {
        if (this.jobs.get(action) === job) this.jobs.delete(action)
        return
      }
      if (this.jobs.get(action) !== job) return

      // Accept once, independently of rendering. A hidden view can still discover its real receipt.
      const receipt = source.open({ cols: 80, rows: 24, resumeOnly: false })
      job.target = {
        ...source,
        observeWhileHidden: true,
        open: (options) => (options.resumeOnly ? source.open(options) : receipt),
        onExit: (code) => {
          void this.finish(action, job, code)
        },
      }
      sessions.show(job.target)
      const { id } = await receipt
      if (this.jobs.get(action) === job) sessions.opened(job.target, id)
    } catch (error) {
      if (this.jobs.get(action) !== job) return
      this.jobs.delete(action)
      this.publish({
        outcome: "openFailed",
        error: error instanceof Error ? error.message : String(error),
      })
    }
  }

  private async finish(action: PackageAction, job: Job, code: number) {
    if (this.jobs.get(action) !== job || job.finishing) return
    job.finishing = true
    // A failed refresh must not erase a known command exit or cause a second package operation.
    const settled = await Promise.allSettled(
      this.deps.refresh.map((source) => Promise.resolve().then(source.run)),
    )
    if (this.jobs.get(action) !== job) return
    this.jobs.delete(action)
    const refreshErrors = settled.flatMap((res, index) => {
      if (res.status === "fulfilled" && res.value) return []
      const name = this.deps.refresh[index].name
      return [res.status === "rejected" ? name + ": " + String(res.reason) : name]
    })
    const outcome = code !== 0 ? "failed" : refreshErrors.length ? "partial" : "succeeded"
    this.publish({ outcome, code, refreshErrors })
  }

  private publish(result: PackageResult) {
    this.result.set(result)
    this.deps.complete(result)
  }
}
