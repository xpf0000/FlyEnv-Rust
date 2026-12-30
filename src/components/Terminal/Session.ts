import { signal } from "nsh"
import { t } from "../../lang/index"
import type { TerminalRequest, TerminalSize } from "./Provider"

/** A view's connection to a PTY. Detaching releases the poll timer and keeps the process alive. */
export class TerminalSession {
  readonly ready = signal(false)
  readonly error = signal("")
  readonly canceled = signal(false)
  readonly exitCode = signal<number | null>(null)
  readonly truncated = signal(false)
  private id?: number
  private after = 0
  private detached = false
  private closing = false
  private epoch = 0
  private timer?: ReturnType<typeof setTimeout>
  private size: TerminalSize = { cols: 80, rows: 24 }
  private input = Promise.resolve()
  private outputError?: string

  constructor(
    private readonly target: TerminalRequest,
    private readonly events: {
      opened?: (id: number) => void
      exited?: (id: number, code: number, canceled: boolean) => void
      ended?: (id: number) => void
      alreadyClosed?: (reason: unknown) => boolean
      drained?: (id: number, code: number, canceled: boolean, postprocessError?: string, outputError?: string) => void
      disconnected?: (reason: unknown, stage: "open" | "read") => void
      focus: () => void
      reset: () => void
      output: (data: string) => void
    },
  ) {}

  async attach(resumeOnly: boolean) {
    try {
      const { id } = await this.target.open({ ...this.size, resumeOnly })
      this.id = id
      // Register accepted commands even when their initiating view has already hidden.
      this.events.opened?.(id)
      if (this.detached) return
      this.ready.set(true)
      this.resize(this.size)
      this.events.focus()
      await this.poll(id, this.epoch)
    } catch (error) {
      this.fail(error)
      if (!this.detached) this.events.disconnected?.(error, "open")
    }
  }

  write(data: string) {
    this.send((id) => this.target.channel.write(id, data))
  }

  resize({ cols, rows }: TerminalSize) {
    const size = { cols: Math.min(1000, Math.max(1, cols)), rows: Math.min(500, Math.max(1, rows)) }
    this.size = size
    this.send((id) => this.target.channel.resize(id, size))
  }

  private send(operation: (id: number) => Promise<unknown>) {
    const id = this.id
    if (id === undefined || this.detached || this.closing || this.exitCode() !== null) return
    // Bridge requests execute on workers. Preserve the order of keyboard input and resizes.
    this.input = this.input
      .then(async () => {
        if (!this.closing) await operation(id)
      })
      .catch((error) => this.fail(error))
  }

  private async poll(id: number, epoch: number) {
    try {
      const batch = await this.target.channel.read(id, this.after)
      if (epoch !== this.epoch) return
      if (batch.truncated) {
        this.events.reset()
        this.truncated.set(true)
      }
      if (batch.data) this.events.output(batch.data)
      this.after = batch.next
      // The UI diagnostic also receives rejected key presses and resizes.
      // Keep failures of the output stream distinct at completion.
      if (batch.error != null) this.outputError = batch.error
      if (batch.error) this.error.set(batch.error)
      this.recordExit(id, batch.code, batch.canceled)
      if (batch.finished && batch.code !== null)
        this.events.drained?.(id, batch.code, batch.canceled, batch.postprocessError, this.outputError)
      if (!batch.finished && epoch === this.epoch) {
        this.timer = setTimeout(
          () => {
            void this.poll(id, epoch)
          },
          batch.more ? 0 : 45,
        )
      }
    } catch (error) {
      if (epoch === this.epoch) {
        this.fail(error)
        this.events.disconnected?.(error, "read")
      }
    }
  }

  async end() {
    const id = this.id
    if (id === undefined || this.closing || this.detached) return
    this.closing = true
    this.cancelPoll()
    try {
      const batch = await this.target.channel.close(id)
      this.recordExit(id, batch.code, batch.canceled)
      this.events.ended?.(id)
    } catch (error) {
      if (this.events.alreadyClosed?.(error)) {
        this.events.ended?.(id)
        return
      }
      this.closing = false
      this.fail(error)
      if (!this.detached) void this.poll(id, this.epoch)
    }
  }

  detach() {
    this.detached = true
    this.cancelPoll()
  }

  private recordExit(id: number, code: number | null, canceled: boolean) {
    if (code === null || this.exitCode() !== null) return
    this.canceled.set(canceled)
    this.exitCode.set(code)
    this.events.exited?.(id, code, canceled)
  }

  private cancelPoll() {
    this.epoch++
    if (this.timer !== undefined) clearTimeout(this.timer)
  }

  private fail(reason: unknown) {
    if (this.detached) return
    const raw = reason instanceof Error ? reason.message : String(reason)
    const message = t(raw)
    this.error.set(
      raw.startsWith("terminal.") && message === raw ? t("error") + " · " + raw : message,
    )
  }
}
