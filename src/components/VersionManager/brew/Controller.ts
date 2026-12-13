import { signal } from "nsh"
import type { TerminalSessions } from "../../Terminal/Sessions"
import { terminalIdentity, type TerminalRequest } from "../../Terminal/Provider"
import type { PackageCommand } from "../Provider"

export type PackageAction = Exclude<PackageCommand, "shell">
export type PackageResult =
  | { outcome: "succeeded" | "failed" | "partial" | "canceled"; code: number; refreshErrors: string[] }
  | { outcome: "openFailed"; error: string }

export interface PackageTasks {
  sessions: TerminalSessions
  confirm: (command: string) => Promise<boolean>
  complete: (result: PackageResult) => void
  busy: () => void
}

type Refresh = ReadonlyArray<{ name: string; run: (succeeded: boolean) => Promise<boolean> }>
interface Dependencies extends PackageTasks {
  shell: TerminalRequest
  request: (action: PackageAction) => TerminalRequest
  refresh: Refresh
}

interface Job {
  target: string
  finishing: boolean
}

/** One module's package operations survive leaving its page. TerminalSessions owns PTY attachment. */
export class PackageTaskController {
  readonly result = signal<PackageResult | null>(null)
  private readonly jobs = new Map<PackageAction, Job>()
  private readonly hasJobs = signal(false)
  protected active = true

  constructor(private readonly deps: PackageTasks) {}

  pending() {
    return this.hasJobs()
  }

  private release(action: PackageAction) {
    this.jobs.delete(action)
    this.hasJobs.set(this.jobs.size > 0)
  }

  activate() {
    this.active = true
  }
  dispose() {
    this.active = false
    this.jobs.clear()
    this.hasJobs.set(false)
  }

  async runTask(action: PackageAction, source: TerminalRequest, refresh: Refresh) {
    if (!this.active) return
    const { sessions } = this.deps
    const existing = sessions.find(source)
    if (existing && !existing.completed) {
      sessions.show(existing.target, true)
      return
    }
    const identity = terminalIdentity(source)
    const pending = this.jobs.get(action)
    if (pending) {
      if (pending.target !== identity) this.deps.busy()
      return
    }
    if (action !== "version" && (this.jobs.has("install") || this.jobs.has("uninstall"))) {
      this.deps.busy()
      return
    }
    const job: Job = { target: identity, finishing: false }
    this.jobs.set(action, job)
    this.hasJobs.set(true)
    try {
      if (action !== "version" && !(await this.deps.confirm(source.title()))) {
        if (this.jobs.get(action) === job) this.release(action)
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
        onExit: (code, canceled) => {
          void this.finish(action, job, code, refresh, canceled)
        },
      })
      if (!target) {
        this.release(action)
        return
      }
      await target.open({ cols: 80, rows: 24, resumeOnly: false })
    } catch (error) {
      if (this.jobs.get(action) !== job) return
      this.release(action)
      this.publish({
        outcome: "openFailed",
        error: error instanceof Error ? error.message : String(error),
      })
    }
  }

  private async finish(action: PackageAction, job: Job, code: number, refresh: Refresh, canceled = false) {
    if (this.jobs.get(action) !== job || job.finishing) return
    job.finishing = true
    // A failed refresh must not erase a known command exit or cause a second package operation.
    const settled = await Promise.allSettled(
      refresh.map((source) => Promise.resolve().then(() => source.run(code === 0 && !canceled))),
    )
    if (this.jobs.get(action) !== job) return
    this.release(action)
    const refreshErrors = settled.flatMap((res, index) => {
      if (res.status === "fulfilled" && res.value) return []
      const name = refresh[index].name
      return [res.status === "rejected" ? name + ": " + String(res.reason) : name]
    })
    const outcome = canceled ? "canceled" : code !== 0 ? "failed" : refreshErrors.length ? "partial" : "succeeded"
    this.publish({ outcome, code, refreshErrors })
  }

  private publish(result: PackageResult) {
    this.result.set(result)
    this.deps.complete(result)
  }
}

export class HomebrewController extends PackageTaskController {
  constructor(private readonly brew: Dependencies) {
    super(brew)
  }

  async run(action: PackageCommand) {
    if (action === "shell") {
      if (this.active) this.brew.sessions.show(this.brew.shell)
      return
    }
    await this.runTask(action, this.brew.request(action), this.brew.refresh)
  }
}
