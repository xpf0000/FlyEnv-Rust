import { signal } from "nsh"
import type { TerminalRef } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { nativeTerminalChannel } from "../../components/Terminal/Provider"
import { TerminalSession } from "../../components/Terminal/Session"
import type { Operations, Source } from "./Wire"

type Phase = "idle" | "opening" | "running" | "finished" | "closing"

export class InstallTerminal {
  readonly phase = signal<Phase>("idle")
  readonly diagnostic = signal("")
  readonly exit = signal<number | null>(null)
  readonly needsResume = signal(false)
  private output = ""
  private session?: TerminalSession
  private display?: TerminalRef

  constructor(
    private readonly client: ModuleClient<Installation, Operations>,
    private readonly refresh: () => Promise<boolean>,
    private readonly current: () => boolean,
  ) {}

  active = () => this.phase() !== "idle"

  start(source: Source) {
    if (!this.current() || this.active()) return
    this.output = ""
    this.exit.set(null)
    this.diagnostic.set("")
    this.needsResume.set(false)
    const current = () => this.current() && this.session === session
    const session = new TerminalSession({
      namespace: "git",
      key: "git-install",
      title: () => "Git",
      channel: nativeTerminalChannel,
      open: options => this.client.specific("openTerminal", { ...options, source, confirmed: !options.resumeOnly }),
    }, {
      opened: () => {
        if (!current()) return
        this.diagnostic.set("")
        this.phase.set("running")
      },
      focus: () => { if (current()) this.display?.focus() },
      reset: () => {
        if (!current()) return
        this.output = ""
        this.display?.reset()
      },
      output: data => {
        if (!current()) return
        this.output = (this.output + data).slice(-65536)
        this.display?.write(data)
      },
      drained: (_id, code) => {
        if (!current()) return
        this.exit.set(code)
        this.phase.set("finished")
        void this.refresh()
      },
      ended: () => {
        if (!current()) return
        session.detach()
        this.session = undefined
        this.phase.set("idle")
        void this.refresh()
      },
      disconnected: (error, stage) => {
        if (!current()) return
        const message = error instanceof Error ? error.message : String(error)
        this.diagnostic.set(message)
        if (stage === "read" || (session.ready() && message !== "terminal.session_missing")) {
          this.needsResume.set(true)
          this.phase.set("running")
        } else {
          session.detach()
          this.session = undefined
          this.phase.set("finished")
        }
      },
    })
    this.session = session
    this.phase.set("opening")
    void session.attach(false)
  }

  async finish() {
    const previous = this.phase()
    const session = this.session
    if (previous !== "running" && previous !== "finished") return
    if (!session) {
      this.phase.set("idle")
      void this.refresh()
      return
    }
    this.phase.set("closing")
    await session.end()
    if (this.current() && this.session === session && this.phase() === "closing") {
      this.diagnostic.set(session.error())
      this.phase.set(previous)
    }
  }

  bind(display: TerminalRef) {
    this.display = display
    if (this.output) display.write(this.output)
    this.resume()
    return () => { if (this.display === display) this.display = undefined }
  }

  resume() {
    if (!this.current() || !this.session || !this.needsResume() || this.phase() !== "running") return
    this.needsResume.set(false)
    this.phase.set("opening")
    void this.session.attach(true)
  }

  write(data: string) { this.session?.write(data) }
  resize(cols: number, rows: number) { this.session?.resize({ cols, rows }) }
  dispose() { this.session?.detach() }
}
