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
  shell: TerminalRequest
  request: (action: PackageAction) => TerminalRequest
  confirm: (command: string) => Promise<boolean>
  refresh: ReadonlyArray<{ name: string; run: () => Promise<boolean> }>
  complete: (result: PackageResult) => void
  busy: () => void
}

interface Job {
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
      sessions.show(this.deps.shell)
      return
    }
    const source = this.deps.request(action)
    const existing = sessions.find(source)
    if (existing && !existing.completed) {
      sessions.show(existing.target, true)
      return
    }
    if (this.jobs.has(action)) return
    if (action !== "version" && (this.jobs.has("install") || this.jobs.has("uninstall"))) {
      this.deps.busy()
      return
    }
    const job: Job = { finishing: false }
    this.jobs.set(action, job)
    try {
      if (action !== "version" && !(await this.deps.confirm(source.title()))) {
        if (this.jobs.get(action) === job) this.jobs.delete(action)
        return
      }
      if (this.jobs.get(action) !== job) return

      // Keep finished output available from the chooser until a new run is accepted.
      if (existing && sessions.find(source) === existing) {
        await existing.target.channel.close(existing.id)
        sessions.ended(existing.target, existing.id)
        if (this.jobs.get(action) !== job) return
      }
      const target = sessions.show({
        ...source,
        observeWhileHidden: true,
        onExit: (code) => {
          void this.finish(action, job, code)
        },
      })
      if (!target) {
        this.jobs.delete(action)
        return
      }
      await target.open({ cols: 80, rows: 24, resumeOnly: false })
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
