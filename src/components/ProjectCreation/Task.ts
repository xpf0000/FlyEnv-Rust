import { signal } from "nsh"
import { BackendError } from "../../bridge"
import { fail } from "../../core/Notification"
import { TerminalSession } from "../Terminal/Session"
import type { TerminalChannel, TerminalOpen, TerminalOpened } from "../Terminal/Provider"

type Phase = "form" | "starting" | "running" | "closing" | "unknown" | "failed" | "created"
type Display = { write(data: string): void; reset(): void; focus(): void }
const message = (error: unknown) => error instanceof Error ? error.message : String(error)

type Fields = { dir: string; framework: string; version: string }
interface Provider<F> {
  choose(): Promise<string | null>
  open(args: F & TerminalOpen & {confirmed: boolean}): Promise<TerminalOpened>
  retry?(args: F & TerminalOpen & {confirmed: boolean}): Promise<boolean>
  channel: TerminalChannel
}

// Views own only their terminal display. The language owns the active task,
// output and command receipt across both entry points.
export abstract class CreationTask<F extends Fields> {
  readonly draft
  protected abstract cleared(): F
  protected abstract exitMessage(code: number): string
  protected abstract canceled(): void

  constructor(readonly module: string, private readonly provider: Provider<F>, initial: F) {
    this.draft = signal<F>(initial)
  }
  readonly visible = signal(false)
  readonly phase = signal<Phase>("form")
  readonly error = signal("")
  readonly choosing = signal(false)
  readonly canceling = signal(false)
  readonly busy = () => ["starting", "running", "closing", "unknown"].includes(this.phase())
  protected validSelection() { return true }
  readonly ready = () => !!this.draft().dir && !!this.draft().version && !this.choosing() &&
    (this.phase() !== "form" || this.validSelection())
  private session?: TerminalSession
  private view?: Display
  private transcript = ""
  protected revision = 0
  private id?: number
  private retryClose?: () => Promise<void>
  private publicationFailed = false

  change = (patch: Partial<F>) => {
    if (this.phase() === "form") this.draft.update(row => ({ ...row, ...patch }))
  }
  choose = async () => {
    if (this.choosing() || this.phase() !== "form") return
    const revision = this.revision
    this.choosing.set(true)
    try {
      const path = await this.provider.choose()
      if (path && revision === this.revision) this.draft.update(row => ({ ...row, dir: path }))
    } catch (error) {
      if (revision === this.revision) fail(error)
    } finally { this.choosing.set(false) }
  }
  hide = () => {
    this.visible.set(false)
    // Title close and Escape preserve the form. Keep a failed
    // publication resumable until the user explicitly cancels or completes it.
    if (!this.busy() && !this.publicationFailed) {
      const draft = this.draft()
      this.reset()
      this.draft.set(draft)
    }
  }
  protected reset() {
    this.revision++
    this.retryClose = undefined
    this.id = undefined
    this.publicationFailed = false
    this.session?.detach()
    this.session = undefined
    this.transcript = ""
    this.error.set("")
    this.phase.set("form")
    this.canceling.set(false)
    this.draft.set(this.cleared())
  }
  bind(view: Display) {
    this.view = view
    if (this.transcript) view.write(this.transcript)
    return () => { if (this.view === view) this.view = undefined }
  }
  write(data: string) { this.session?.write(data) }
  resize(cols: number, rows: number) { this.session?.resize({ cols, rows }) }

  private interrupt(id: number, revision: number) {
    void this.provider.channel.write(id, "\x03").catch(error => {
      if (revision !== this.revision || this.phase() !== "running") return
      this.canceling.set(false)
      this.error.set(message(error))
      if (!this.visible()) fail(error)
    })
  }
  private async publish(revision: number) {
    this.phase.set("closing")
    try {
      const success = await this.provider.retry!({
        ...this.draft(), confirmed: true, cols: 80, rows: 24, resumeOnly: false,
      })
      if (revision !== this.revision) return
      this.publicationFailed = false
      if (success) {
        this.error.set("")
        this.phase.set("created")
      } else {
        // The command produced no staging directory. There is no merge to resume.
        this.phase.set("failed")
        this.submit()
      }
    } catch (error) {
      if (revision !== this.revision) return
      this.error.set(message(error))
      this.phase.set("failed")
      if (!this.visible()) fail(error)
    }
  }
  submit = () => {
    const resume = this.phase() === "unknown"
    if (!this.ready() || (this.busy() && !resume)) return
    if (this.phase() === "created") return
    if (this.retryClose) {
      void this.retryClose()
      return
    }
    const form = this.draft()
    const revision = ++this.revision
    if (this.publicationFailed) {
      void this.publish(revision)
      return
    }
    this.id = undefined
    this.session?.detach()
    this.view?.reset()
    this.transcript = ""
    this.error.set("")
    this.phase.set("starting")
    const current = () => revision === this.revision
    const channel = this.provider.channel
    const session = new TerminalSession({
      namespace: this.module, key: "create-project", title: () => form.framework, channel,
      open: size => this.provider.open({ ...form, ...size, confirmed: true }),
    }, {
      opened: id => {
        if (!current()) { void channel.close(id).catch(fail); return }
        this.id = id
        this.phase.set("running")
        if (this.canceling()) this.interrupt(id, revision)
      },
      focus: () => this.view?.focus(),
      output: data => {
        this.transcript = (this.transcript + data).slice(-65536)
        this.view?.write(data)
      },
      reset: () => { this.transcript = ""; this.view?.reset() },
      disconnected: (cause, stage) => {
        if (!current()) return
        const unknown = stage === "read" || !(cause instanceof BackendError) ||
          ["worker", "native_error"].includes(cause.code)
        this.error.set(message(cause))
        this.phase.set(unknown ? "unknown" : "failed")
        this.canceling.set(false)
        if (!this.visible()) fail(cause)
      },
      drained: (id, code, canceled, problem) => {
        if (!current()) return
        // The receipt is authoritative even when the subsequent close
        // response is lost. Reconnect must never submit the command again.
        const close = async () => {
          this.phase.set("closing")
          try { await channel.close(id) }
          catch (cause) {
            if (!current()) return
            if (message(cause) !== "terminal.session_missing") {
              this.error.set(message(cause))
              this.phase.set("unknown")
              this.canceling.set(false)
              return
            }
          }
          if (!current()) return
          this.retryClose = undefined
          session.detach()
          this.session = undefined
          this.id = undefined
          this.canceling.set(false)
          // A late Ctrl+C cannot undo a completed command or its file operations.
          if (canceled) {
            this.canceled()
            return
          }
          this.publicationFailed = !!problem && !!this.provider.retry
          // Delivery and display errors cannot undo a successful command.
          // Keep the warning visible without offering to run it a second time.
          const reason = problem || (code ? this.exitMessage(code) : "")
          const warning = reason || session.error()
          this.error.set(warning)
          this.phase.set(reason ? "failed" : "created")
          if (warning && !this.visible()) fail(warning)
        }
        this.retryClose = close
        void close()
      },
    })
    this.session = session
    void session.attach(resume)
  }
  protected dismiss() { this.visible.set(false); this.reset() }
  cancel = () => {
    if (!this.busy()) { this.dismiss(); return }
    if (this.canceling() || this.phase() === "closing") return
    this.canceling.set(true)
    if (this.phase() === "unknown") this.submit()
    else if (this.phase() === "running" && this.id !== undefined) this.interrupt(this.id, this.revision)
  }
  dispose = () => {
    this.reset()
    this.view = undefined
    this.visible.set(false)
  }
}
