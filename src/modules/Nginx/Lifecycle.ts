import type { ServiceAction } from "../../core/Module/ModuleInstalledItem"

type Action = (action: ServiceAction, bin?: string, bound?: boolean, interactive?: boolean) => Promise<boolean>

// Nginx admits one start across all versions. A queued start spends its budget
// waiting for the preceding stop, including a stop that never replies.
export class NginxLifecycle {
  private starting?: Promise<boolean>
  private stopping?: Promise<boolean>
  private deadline?: Promise<never>
  private expire?: () => void

  constructor(private readonly timeout: () => Error, private readonly report: (error: Error) => void) {}

  guard<T>(work: Promise<T>) {
    return this.deadline ? Promise.race([work, this.deadline]) : work
  }

  reset() {
    this.expire?.()
    this.deadline = this.expire = this.starting = this.stopping = undefined
  }

  wrap(run: Action): Action {
    return (action, bin, bound, interactive) => {
      if (action === "stop") {
        if (this.stopping) return this.stopping
        const previous = this.starting
        const task = previous
          ? previous.then(ok => ok && this.stopping === stop && run(action, bin, bound, interactive))
          : run(action, bin, bound, interactive)
        const stop: Promise<boolean> = task.finally(() => {
          if (this.stopping === stop) this.stopping = undefined
        })
        this.stopping = stop
        return stop
      }
      if (action !== "start") return run(action, bin, bound, interactive)
      if (this.starting) return this.starting

      const previous = this.stopping
      let timer: ReturnType<typeof setTimeout>
      const deadline = new Promise<never>((_, reject) => {
        this.expire = () => reject(this.timeout())
        timer = setTimeout(this.expire, 360_000)
      })
      this.deadline = deadline
      const start: Promise<boolean> = (async () => {
        if (previous && !await Promise.race([previous, deadline])) return false
        if (this.deadline !== deadline) return false
        // The provider races the bridge call so the controller releases busy
        // and ignores any late result before resolving our shared promise.
        return run(action, bin, bound, interactive)
      })().catch(error => {
        if (this.deadline === deadline) this.report(error)
        return false
      }).finally(() => {
        clearTimeout(timer)
        if (this.starting === start) this.deadline = this.expire = this.starting = undefined
      })
      this.starting = start
      return start
    }
  }
}
