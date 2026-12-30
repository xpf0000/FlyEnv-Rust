import type { Service } from "../../bridge"

interface RestartOwner {
  status(): Service | null
  readStatus?(): Promise<Service>
  selected(): string
  available(): boolean
  busy(): boolean
  retryRestart?: boolean
  restartEachSave?: boolean
  restart(bin: string, generation: number): Promise<Service>
  observe(service: Service): void
  activity(delta: number): void
  fail(error: unknown, state?: Service): void
}

interface Target {
  bin: string
  generation: number
  applying?: Map<object | undefined, Save>
}

interface Save {
  started: number
  changed: boolean
  afterStart?: number
  completed?: number
}

// The module owns the timer through page changes. A write remembers the specific
// running instance before sending the file to disk. Explicit lifecycle actions
// invalidate that intent, including writes whose replies have yet to arrive.
export class ConfigRestarts {
  private target?: Target
  private readonly timers = new Set<ReturnType<typeof setTimeout>>()

  constructor(private readonly owner: RestartOwner) {}

  cancel() {
    this.clearTimers()
    this.target = undefined
  }

  private clearTimers() {
    for (const timer of this.timers) clearTimeout(timer)
    this.timers.clear()
  }

  capture(document?: object): (() => void) | undefined {
    const bin = this.owner.selected()
    const each = this.owner.restartEachSave
    if (!bin || !this.owner.available() || (!each && this.owner.busy())) return
    let target = this.target
    if (!target?.applying || target.bin !== bin) {
      const state = this.owner.status()
      if (state?.bin !== bin || !state.generation ||
        (state.state !== "running" && !(each && state.state === "stopping"))) return
      if (target?.generation !== state.generation || target.bin !== bin) {
        this.cancel()
        target = { bin, generation: state.generation }
        this.target = target
      }
    }
    const captured = target
    return () => {
      if (!this.current(captured)) return
      // Conf/setup.ts tracks lastSaveTime per editor, after the write. A
      // different editor has no pending restart to follow during this flight.
      if (captured.applying) {
        const save = captured.applying.get(each ? document : undefined)
        if (save && (!each || Date.now() > save.started)) save.changed = true
        return
      }
      if (each) {
        const state = this.owner.status()
        if (this.owner.busy() || state?.state !== "running" || state.bin !== bin ||
          state.generation !== captured.generation) return
      }
      this.schedule(captured, each ? document : undefined)
    }
  }

  private current(target: Target) {
    return this.target === target && this.owner.available() && this.owner.selected() === target.bin
  }

  private schedule(target: Target, document?: object, retries = 0) {
    if (!this.owner.restartEachSave) this.clearTimers()
    const timer = setTimeout(() => {
      this.timers.delete(timer)
      if (!this.current(target)) return
      const save = { started: Date.now(), changed: false }
      if (!target.applying) void this.apply(target, document, save, retries)
      else if (this.owner.restartEachSave) {
        // Every expired Conf timer advances that editor's lastRestartTime.
        target.applying.set(document, save)
        this.join(target, document, save, retries)
      }
    }, 800)
    this.timers.add(timer)
  }

  // ModuleInstalledItem.stop() shares an in-flight stop. During startup it
  // waits for that exact start to succeed before stopping the new process.
  private join(target: Target, document: object | undefined, save: Save, retries: number) {
    const before = target.generation
    const record = (state: Service | null) => {
      if (state?.bin !== target.bin || !state.generation || state.generation === before ||
        (state.state !== "starting" && state.state !== "running") || !this.current(target)) return
      if (target.applying?.get(document) === save) {
        save.afterStart = state.generation
        return
      }
      // A status reply may arrive after restartSaved. Do not hold the controls
      // while waiting. Only follow a success that still owns this generation.
      const live = this.owner.status()
      if (!target.applying && !this.owner.busy() && save.completed === state.generation &&
        target.generation === state.generation && live?.generation === state.generation &&
        live.bin === target.bin && live.state === "running") {
        void this.apply(target, document, { started: save.started, changed: false }, retries)
      }
    }
    record(this.owner.status())
    // The periodic status tick can still show the previous stop. A missed
    // observation must never authorize a restart of an unknown generation.
    if (!save.afterStart) void this.owner.readStatus?.().then(record, () => {})
  }

  private async apply(target: Target, document: object | undefined, save: Save, retries: number) {
    target.applying = new Map([[document, save]])
    let received: Service | undefined
    let retry = false
    this.owner.activity(1)
    try {
      while (this.current(target)) {
        received = undefined
        const state = await this.owner.restart(target.bin, target.generation)
        received = state
        if (!this.current(target)) return
        this.owner.observe(state)
        if (state.state !== "running" || state.bin !== target.bin || !state.generation) {
          throw Error(state.error || "Service did not restart")
        }
        target.generation = state.generation
        const waiting = new Map<object | undefined, Save>()
        for (const [editor, edit] of target.applying) {
          edit.completed = state.generation
          if (edit.afterStart !== state.generation) continue
          edit.afterStart = undefined
          waiting.set(editor, edit)
        }
        if (!waiting.size) break
        target.applying = waiting
      }
    } catch (error) {
      if (!this.current(target)) return
      const code = (error as { code?: string } | null)?.code
      if (code === "superseded" || code === "closed" || code === "closing") {
        this.cancel()
        return
      }
      // The original restart resolves ordinary service errors as strings.
      // Our bridge rejects them with a code. Never replay a lost native reply.
      const each = this.owner.restartEachSave
      const retryable = each ? !received && !code : (code === "busy" || this.owner.retryRestart)
      // In debounced mode an intervening write resets the budget at commit.
      // A retry for this failure also applies that pending write.
      if (!each && save.changed) retries = 0
      retry = !!retryable && retries < 1
      if (!retry) this.owner.fail(error, received)
    } finally {
      const pending = target.applying
      target.applying = undefined
      this.owner.activity(-1)
      if (this.current(target)) {
        for (const [editor, edit] of pending) {
          if (edit.changed || retry) this.schedule(target, editor, retry ? retries + 1 : 0)
        }
      }
    }
  }
}
