import { signal } from "nsh"
import { request } from "../../bridge"
import { t } from "../../i18n"
import type { TerminalAction } from "../../Terminal"

export interface TerminalRequest {
  key: string
  action: TerminalAction
  title: () => string
  confirmed?: boolean
  observeWhileHidden?: boolean
  onExit?: (code: number) => void
}
interface Session {
  id: number
  target: TerminalRequest
  reading: boolean
  completed: boolean
}
export class TerminalSessions {
  readonly current = signal<{ target: TerminalRequest; resume: boolean } | null>(null)
  readonly known = signal<Session[]>([])
  readonly chooser = signal(false)
  private disposed = false
  readonly shell: TerminalRequest
  constructor(onShellExit: () => void) {
    this.shell = {
      key: "flyenv-shell",
      action: "shell",
      title: () => t("terminal"),
      onExit: onShellExit,
    }
  }
  activate() {
    this.disposed = false
  }
  show(target: TerminalRequest, resume = false) {
    this.chooser.set(false)
    this.current.set({ target, resume })
  }
  open() {
    if (this.known().length) this.chooser.set(true)
    else this.show(this.shell)
  }
  hide() {
    this.current.set(null)
  }
  opened(target: TerminalRequest, id: number) {
    if (this.disposed || this.known().some((session) => session.id === id)) return
    this.known.update((sessions) => [
      ...sessions.filter((session) => session.target.key !== target.key),
      { id, target, reading: false, completed: false },
    ])
  }
  ended(id: number) {
    this.known.update((sessions) => sessions.filter((session) => session.id !== id))
  }
  exited(id: number, code: number) {
    const session = this.known().find((item) => item.id === id)
    if (!session || session.completed) return
    session.completed = true
    session.target.onExit?.(code)
  }
  tick() {
    for (const session of this.known()) {
      if (
        !session.target.observeWhileHidden ||
        session.completed ||
        session.reading ||
        this.current()?.target.key === session.target.key
      )
        continue
      session.reading = true
      // A cursor past the last frame returns the exit status without copying terminal output.
      void request<{ code: number | null }>("terminal.read", {
        id: session.id,
        after: Number.MAX_SAFE_INTEGER,
      })
        .then(({ code }) => {
          if (code !== null) this.exited(session.id, code)
        })
        .catch((error) => {
          if (error instanceof Error && error.message === "terminal.session_missing")
            this.ended(session.id)
        })
        .finally(() => {
          session.reading = false
        })
    }
  }
  dispose() {
    this.disposed = true
    this.known.set([])
    this.hide()
  }
}
