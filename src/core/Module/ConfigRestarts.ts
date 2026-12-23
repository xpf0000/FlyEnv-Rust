import type { Service } from "../../bridge"

interface RestartOwner {
  status(): Service | null
  selected(): string
  available(): boolean
  busy(): boolean
  retryRestart?: boolean
  restart(bin: string, generation: number): Promise<Service>
  observe(service: Service): void
  activity(delta: number): void
  fail(error: unknown): void
}

interface Target {
  bin: string
  generation: number
  running: boolean
  changed: boolean
  retries: number
}

// The module owns the timer through page changes. A write remembers the specific
// running instance before sending the file to disk. Explicit lifecycle actions
// invalidate that intent, including writes whose replies have yet to arrive.
export class ConfigRestarts {
  private target?: Target
  private timer?: ReturnType<typeof setTimeout>

  constructor(private readonly owner: RestartOwner) {}

  cancel() {
    clearTimeout(this.timer)
    this.timer = undefined
    this.target = undefined
  }

  capture(): (() => void) | undefined {
    const bin = this.owner.selected()
    if (!bin || !this.owner.available() || this.owner.busy()) return
    let target = this.target
    if (!target?.running || target.bin !== bin) {
      const state = this.owner.status()
      if (state?.state !== "running" || state.bin !== bin || !state.generation) return
      if (target?.generation !== state.generation || target.bin !== bin) {
        this.cancel()
        target = { bin, generation: state.generation, running: false, changed: false, retries: 0 }
        this.target = target
      }
    }
    const captured = target
    return () => {
      if (!this.current(captured)) return
      captured.changed = true
      captured.retries = 0
      if (!captured.running) this.schedule(captured)
    }
  }

  private current(target: Target) {
    return this.target === target && this.owner.available() && this.owner.selected() === target.bin
  }

  private schedule(target: Target) {
    clearTimeout(this.timer)
    this.timer = setTimeout(() => void this.apply(target), 800)
  }

  private async apply(target: Target) {
    if (!this.current(target)) return
    target.changed = false
    target.running = true
    this.owner.activity(1)
    try {
      const state = await this.owner.restart(target.bin, target.generation)
      if (!this.current(target)) return
      this.owner.observe(state)
      if (state.state !== "running" || state.bin !== target.bin || !state.generation) {
        throw Error(state.error || "Service did not restart")
      }
      target.generation = state.generation
    } catch (error) {
      if (!this.current(target)) return
      const code = (error as { code?: string } | null)?.code
      if (code === "superseded" || code === "closed" || code === "closing") {
        this.cancel()
        return
      }
      if ((code === "busy" || this.owner.retryRestart) && target.retries < 1) {
        target.retries++
        target.changed = true
      } else {
        this.owner.fail(error)
      }
    } finally {
      target.running = false
      this.owner.activity(-1)
      if (target.changed && this.current(target)) this.schedule(target)
    }
  }
}
