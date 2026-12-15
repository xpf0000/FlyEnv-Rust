import { signal } from "nsh"
import type { TerminalRef } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { TerminalChannel } from "../../components/Terminal/Provider"
import { TerminalSession } from "../../components/Terminal/Session"
import { t } from "../../lang"
import type { Mode, Operations, Outcome, Site } from "./Wire"

type Phase = "idle" | "mounting" | "opening" | "running" | "disconnected" | "canceling" |
  "finishing" | "finishFailed" | "finished" | "confirming"

const diagnostic = (error: unknown) => t(error instanceof Error ? error.message : String(error))

// The module owns a single transaction across page mounts. Only the first mounted
// terminal may launch it. Retrying a read, finish, or confirm never starts a new PTY.
export class MkCertTask {
  readonly phase = signal<Phase>("idle")
  readonly error = signal("")
  readonly results = signal<Outcome[]>([])
  readonly selection = signal("")
  readonly active = () => this.phase() !== "idle"
  readonly canCancel = () => ["mounting", "opening", "running", "disconnected"].includes(this.phase())
  readonly canRetry = () => ["disconnected", "finishFailed"].includes(this.phase())
  private mode: Mode = "install"
  private session?: TerminalSession
  private display?: TerminalRef
  private id?: number
  private canceled = false
  private output = ""
  private targets: Site[] = []

  constructor(readonly client: ModuleClient<Installation, Operations>, private readonly current: () => boolean,
    private readonly channel: TerminalChannel) {}

  start(bin: string, mode: Mode, targets: Site[]) {
    if (!this.current() || this.active() || !bin || (mode === "generate" && !targets.length)) return
    if (mode === "generate") this.results.set([])
    this.mode = mode
    this.targets = targets
    this.error.set("")
    this.output = ""
    this.canceled = false
    this.selection.set(bin)
    let ticket: number | undefined
    let launchSent = false
    const missing = (error: unknown) => error instanceof Error && error.message === "terminal.session_missing"
    const live = () => this.current() && this.session === session
    const session = new TerminalSession({
      namespace: "mkcert", key: "mkcert-task", title: () => "MkCert", channel: this.channel,
      open: async options => {
        if (!options.resumeOnly) {
          ticket = await this.client.specific("prepare", {
            mode, bin, targets: targets.map(({ id, revision }) => ({ id, revision })),
          })
          if (this.canceled || !live()) {
            await this.client.specific("discard", { id: ticket })
            throw new Error(t("cancel"))
          }
        }
        if (ticket === undefined) throw new Error("terminal.session_missing")
        launchSent = true
        const request = { ...options, ticket, confirmed: !options.resumeOnly }
        try {
          return await this.client.specific("openTerminal", request)
        } catch (error) {
          if (options.resumeOnly) throw error
          // An open reply can be lost after spawn. Reattach without launching a second copy.
          try {
            return await this.client.specific("openTerminal", { ...request, resumeOnly: true, confirmed: false })
          } catch (resumeError) {
            if (!missing(resumeError)) throw resumeError
            launchSent = false
            throw error
          }
        }
      },
    }, {
      opened: id => {
        if (!live()) return
        this.id = id
        if (this.canceled) void this.finish()
        else this.phase.set("running")
      },
      focus: () => { if (live()) this.display?.focus() },
      reset: () => {
        if (!live()) return
        this.output = ""
        this.display?.reset()
      },
      output: data => {
        if (!live()) return
        this.output = (this.output + data).slice(-65536)
        this.display?.write(data)
      },
      drained: (_id, code, canceled, postprocessError) => {
        if (!live() || this.phase() !== "running") return
        this.canceled = canceled
        this.error.set(postprocessError || session.error() || (code ? t("terminalExit", { code }) : ""))
        void this.finish()
      },
      disconnected: error => {
        if (!live()) return
        this.error.set(diagnostic(error))
        if (this.id !== undefined) {
          if (this.canceled) void this.finish()
          else this.phase.set("disconnected")
          return
        }
        if (launchSent && !missing(error)) {
          this.phase.set("disconnected")
          return
        }
        this.beforeOpenFailed(this.error())
      },
    })
    this.session = session
    this.phase.set("mounting")
  }

  bind(display: TerminalRef) {
    this.display = display
    if (this.output) display.write(this.output)
    if (this.phase() === "mounting") {
      this.phase.set("opening")
      void this.session?.attach(false)
    } else if (this.phase() === "disconnected") this.retry()
    return () => { if (this.display === display) this.display = undefined }
  }

  retry() {
    if (!this.current() || !this.canRetry()) return
    this.error.set("")
    if (this.phase() === "finishFailed") void this.finish()
    else {
      this.phase.set("opening")
      void this.session?.attach(true)
    }
  }

  private beforeOpenFailed(error: string) {
    if (this.mode === "generate") this.results.set(this.targets.map(site => ({ ...site, ok: false, error })))
    if (this.canceled && this.mode === "install") this.close()
    else this.phase.set("finished")
  }

  cancel() {
    if (!this.canCancel()) return
    this.canceled = true
    if (this.phase() === "mounting") {
      this.beforeOpenFailed(t("cancel"))
    } else if (this.phase() === "opening") {
      // Preparation checks cancellation before launch. A sent launch needs its native id.
      this.phase.set("canceling")
    } else if (this.id === undefined) this.retry()
    else void this.finish()
  }

  private async finish() {
    if (this.id === undefined) return
    this.phase.set("finishing")
    this.session?.detach()
    try {
      const outcomes = await this.client.specific("finish", { id: this.id, cancel: this.canceled })
      if (!this.current()) return
      if (this.mode === "generate") this.results.set(outcomes)
      this.phase.set("finished")
      if (this.canceled && this.mode === "install") await this.confirm()
    } catch (error) {
      if (!this.current()) return
      this.error.set(diagnostic(error))
      this.phase.set("finishFailed")
    }
  }

  async confirm() {
    if (!this.current() || this.phase() !== "finished") return
    if (this.id === undefined) return this.close()
    this.phase.set("confirming")
    try {
      const outcomes = await this.client.specific("confirm", { id: this.id })
      if (!this.current()) return
      if (this.mode === "generate") this.results.set(outcomes)
      this.close()
    } catch (error) {
      if (!this.current()) return
      this.error.set(diagnostic(error))
      this.phase.set("finished")
    }
  }

  private close() {
    this.session?.detach()
    this.session = undefined
    this.id = undefined
    this.targets = []
    this.output = ""
    this.phase.set("idle")
  }

  write(data: string) { this.session?.write(data) }
  resize(cols: number, rows: number) { this.session?.resize({ cols, rows }) }
  dispose() { this.session?.detach() }
}
