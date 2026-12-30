import { signal } from "nsh"
import type { CommandEnvironment } from "../../bridge"

// One application-wide reader. A timed-out or superseded request may still
// resolve in the native worker, but cannot publish over a newer result.
export class CommandStore {
  readonly state = signal<CommandEnvironment | null>(null)
  readonly unavailable = signal(false)
  readonly repairNeeded = signal(false)
  readonly pending = signal<string[]>([])
  private until = 0
  private flight?: Promise<void>
  private finish?: () => void
  private writes: Promise<unknown> = Promise.resolve()

  constructor(private read: () => Promise<CommandEnvironment>) {}

  load() {
    if (this.flight) return this.flight
    if (Date.now() < this.until) return Promise.resolve()
    const pending = new Promise<void>((resolve, reject) => {
      const settle = (value?: CommandEnvironment, error?: unknown) => {
        if (this.finish !== settle) return
        this.finish = undefined
        this.flight = undefined
        clearTimeout(timeout)
        if (value) this.publish(value)
        if (error) {
          this.unavailable.set(true)
          reject(error)
        }
        else resolve()
      }
      this.finish = settle
      const timeout = setTimeout(() => settle(undefined, new Error("PATH timeout")), 20_000)
      Promise.resolve().then(this.read).then(settle, error => settle(undefined, error))
    })
    this.flight = pending
    return pending
  }

  // An HKLM read can fail both on initial load and after a successful
  // write. Keep the confirmed aliases, selection and revision, retain the
  // previous PATH, and retry only the read on the next refresh.
  private publish(value: CommandEnvironment) {
    const partial = value.inherited !== undefined && !!value.refreshError
    this.until = partial ? 0 : Date.now() + 60_000
    this.unavailable.set(partial)
    this.state.set(partial ? { ...value, inherited:this.state()?.inherited ?? value.inherited } : value)
  }

  invalidate() {
    this.until = 0
    this.finish?.()
  }

  savedWithoutProfile() {
    this.invalidate()
    this.state.set(null)
    this.repairNeeded.set(true)
  }

  async change(bin: string, write: (previous: CommandEnvironment) => Promise<CommandEnvironment | null>) {
    if (this.pending().includes(bin)) return null
    this.pending.update(list => [...list, bin])
    const run = async () => {
      if (!this.state()) await this.load()
      const before = this.state()
      if (!before) throw new Error("PATH unavailable")
      const result = await write(before)
      if (result) {
        this.invalidate()
        this.publish(result)
        this.repairNeeded.set(false)
      }
      return result
    }
    const job = this.writes.then(run, run)
    this.writes = job
    try {
      return await job
    } finally {
      this.pending.update(list => list.filter(item => item !== bin))
    }
  }
}
