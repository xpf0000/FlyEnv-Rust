import { signal } from "nsh"
import { shellTerminal, type TerminalRequest } from "./Provider"

interface KnownSession {
  id: number
  target: TerminalRequest
  reading: boolean
  completed: boolean
}
export class TerminalSessions {
  readonly current = signal<{ target: TerminalRequest; resume: boolean } | null>(null)
  readonly known = signal<KnownSession[]>([])
  readonly chooser = signal(false)
  readonly shell: TerminalRequest
  private disposed = false
  private generation = 0
  get lifecycleGeneration() {
    return this.generation
  }

  constructor(
    onShellExit: () => void,
    shell = shellTerminal("flyenv-shell", { onExit: onShellExit }),
  ) {
    this.shell = shell
  }
  activate() {
    this.disposed = false
  }
  show(target: TerminalRequest, resume = false) {
    if (this.disposed) return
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
    if (
      this.disposed ||
      this.known().some((session) => session.id === id && session.target.key === target.key)
    )
      return
    this.known.update((sessions) => [
      ...sessions.filter((session) => session.target.key !== target.key),
      { id, target, reading: false, completed: false },
    ])
  }
  ended(key: string, id: number) {
    this.known.update((sessions) =>
      sessions.filter((session) => session.target.key !== key || session.id !== id),
    )
  }
  exited(key: string, id: number, code: number) {
    const session = this.known().find((item) => item.target.key === key && item.id === id)
    if (!session || session.completed) return
    session.completed = true
    this.known.update((sessions) => [...sessions])
    session.target.onExit?.(code)
  }
  needsObservation() {
    return this.known().some((session) => session.target.observeWhileHidden &&
      !session.completed && this.current()?.target.key !== session.target.key)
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
      void session.target.channel
        .read(session.id, Number.MAX_SAFE_INTEGER)
        .then(({ code }) => {
          if (code !== null && this.known().includes(session))
            this.exited(session.target.key, session.id, code)
        })
        .catch((error) => {
          if (
            error instanceof Error &&
            error.message === "terminal.session_missing" &&
            this.known().includes(session)
          ) {
            this.ended(session.target.key, session.id)
          }
        })
        .finally(() => {
          session.reading = false
        })
    }
  }
  dispose() {
    this.generation++
    this.disposed = true
    this.known.set([])
    this.hide()
  }
}
