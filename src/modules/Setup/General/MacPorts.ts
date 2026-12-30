import { signal } from "nsh"
import type { TerminalRef } from "nsh/base"
import { BackendError, request, type MacPortsApply, type MacPortsOutcome, type MacPortsPreview, type MacPortsReceipt,
  type MacPortsReport, type MacPortsSelection, type TerminalOpened } from "../../../bridge"
import { nativeTerminalChannel, type TerminalRequest, type TerminalSize } from "../../../components/Terminal/Provider"
import { TerminalSession } from "../../../components/Terminal/Session"
import { briefMessage, messageError, messageSuccess } from "../../../core/Notification"
import { t } from "../../../lang"

function uncertain(error: unknown) {
  return !(error instanceof BackendError) || error.code === "native_error"
}

async function preview(source: string, previousToken?: string) {
  let timer: ReturnType<typeof setTimeout> | undefined
  try {
    return await Promise.race([
      request<MacPortsPreview>("settings.macPortsPreview", { source, previousToken } satisfies MacPortsSelection),
      new Promise<never>((_, reject) => {
        timer = setTimeout(() => reject(new Error(t("general.base.fail"))), 30_000)
      }),
    ])
  } finally {
    clearTimeout(timer)
  }
}

// The operation owns the PTY. Changing tabs releases only the display.
export class MacPortsController {
  readonly busy = signal(false)
  readonly preview = signal<MacPortsPreview | undefined>(undefined)
  readonly outcomes = signal<MacPortsOutcome[]>([])
  readonly hasOutput = signal(false)
  private terminal?: TerminalRef
  private session?: TerminalSession
  private size?: TerminalSize
  private history = ""
  private pending?: MacPortsReceipt

  async prepare(source: string) {
    if (this.busy()) return
    this.busy.set(true)
    try {
      if (this.pending) await this.receipt(this.pending)
      const snapshot = await preview(source, this.preview()?.token)
      this.preview.set(snapshot)
      this.outcomes.set([])
      this.hasOutput.set(false)
      this.history = ""
      this.terminal?.reset()
    } catch (error) {
      messageError(error)
    } finally {
      this.busy.set(false)
    }
  }

  mount(view: TerminalRef) {
    this.terminal = view
    if (this.history) view.write(this.history)
    if (this.session) view.focus()
  }
  detach(view?: TerminalRef) {
    if (view === this.terminal) this.terminal = undefined
  }
  write(data: string) { this.session?.write(data) }
  resize(size: TerminalSize) {
    this.size = size
    this.session?.resize(size)
  }

  private async receipt(body: MacPortsReceipt, reason?: unknown) {
    const read = () => request<MacPortsReport>("settings.macPortsReport", body)
    this.pending = body
    const result = await read().catch(error => {
      if (!uncertain(error)) throw error
      // The native owner keeps the last receipt even after releasing its
      // successful snapshot. Reading it again does not re-run the installation.
      return read()
    })
    this.pending = undefined
    this.outcomes.set(result.outcomes)
    if (result.completed) {
      this.preview.set(undefined)
      messageSuccess("general.base.success")
    } else if (reason) messageError(reason)
    else briefMessage("general.base.fail", true)
  }

  apply() {
    const snapshot = this.preview()
    if (!snapshot || this.busy()) return
    this.busy.set(true)
    if (this.pending) {
      void this.receipt(this.pending).catch(messageError).finally(() => this.busy.set(false))
      return
    }
    this.outcomes.set(snapshot.files.map(file => ({ path: file.path, status: "unknown" })))
    this.history = ""
    this.terminal?.reset()
    this.hasOutput.set(true)
    const token = snapshot.token
    let mayHaveOpened = false
    const target: TerminalRequest = {
      namespace: "settings", key: "macports-source-" + token, title: () => t("terminal"),
      channel: nativeTerminalChannel,
      async open(options) {
        const open = (resumeOnly: boolean) => request<TerminalOpened>("settings.macPortsApply",
          { token, ...options, resumeOnly } satisfies MacPortsApply)
        try { return await open(options.resumeOnly) }
        catch (error) {
          if (options.resumeOnly || !uncertain(error)) throw error
          // A lost acknowledgement may only resume, never install twice.
          try { return await open(true) } catch (resumeError) {
            mayHaveOpened = uncertain(resumeError)
            throw error
          }
        }
      },
    }
    const finish = async (interrupted: boolean, reason?: unknown) => {
      session.detach()
      this.session = undefined
      try {
        if (!mayHaveOpened) throw reason
        await this.receipt({ token, interrupted }, reason)
      } catch (error) {
        messageError(error)
      } finally {
        this.busy.set(false)
      }
    }
    const session = new TerminalSession(target, {
      opened: () => { mayHaveOpened = true },
      focus: () => this.terminal?.focus(),
      reset: () => { this.history = ""; this.terminal?.reset() },
      output: chunk => {
        this.history = (this.history + chunk).slice(-65536)
        this.terminal?.write(chunk)
      },
      drained: () => void finish(false),
      disconnected: reason => void finish(true, reason),
    })
    this.session = session
    if (this.size) session.resize(this.size)
    void session.attach(false)
  }
}
