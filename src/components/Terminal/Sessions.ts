import { signal } from "nsh"
import {
  shellTerminal,
  terminalIdentity,
  type TerminalOpen,
  type TerminalOpened,
  type TerminalRequest,
} from "./Provider"

interface KnownSession {
  id: number
  target: TerminalRequest
  reading: boolean
  completed: boolean
}

export class TerminalSessions {
  readonly current = signal<{
    target: TerminalRequest
    resume: boolean
    generation: number
  } | null>(null)
  readonly known = signal<KnownSession[]>([])
  readonly chooser = signal(false)
  readonly shell: TerminalRequest
  // One binding per accepted lifetime, including the time before the first native receipt.
  private readonly bindings = new Map<string, TerminalRequest>()
  private reopening = new Map<string, Promise<void>>()
  private navigation = 0
  private disposed = false
  private generation = 0

  constructor(
    onShellExit: () => void,
    shell = shellTerminal("flyenv-shell", { onExit: onShellExit }),
  ) {
    this.shell = shell
  }
  activate() {
    this.disposed = false
  }
  owns(namespace: string) {
    return [...this.bindings.values()].some((item) => item.namespace === namespace)
  }
  find(target: TerminalRequest) {
    const binding = this.bindings.get(terminalIdentity(target))
    return this.known().find((session) => session.target === binding)
  }
  show(source: TerminalRequest, resume = false) {
    if (this.disposed) return
    this.navigation++
    const identity = terminalIdentity(source)
    let target = this.bindings.get(identity)
    if (!target) {
      target = this.bind(source, identity)
      this.bindings.set(identity, target)
    }
    this.chooser.set(false)
    if (this.current()?.target !== target)
      this.current.set({
        target,
        resume: resume || !!this.find(target),
        generation: ++this.generation,
      })
    return target
  }
  /** An explicit launch reuses a running command and starts a new session after its confirmed exit. */
  run(source: TerminalRequest): Promise<void> {
    if (this.disposed) return Promise.resolve()
    const identity = terminalIdentity(source)
    const pending = this.reopening.get(identity)
    if (pending) return pending
    const previous = this.find(source)
    if (!previous || !previous.completed) {
      this.show(source)
      return Promise.resolve()
    }
    const navigation = ++this.navigation
    const next = previous.target.channel.close(previous.id).then(() => {
      if (this.find(source) !== previous) return
      const visible = !this.disposed && this.navigation === navigation
      this.ended(previous.target, previous.id)
      if (visible) this.show(source)
    }).finally(() => { this.reopening.delete(identity) })
    this.reopening.set(identity, next)
    return next
  }
  private bind(source: TerminalRequest, identity: string) {
    let flight: Promise<TerminalOpened> | undefined
    let receipt: TerminalOpened | undefined
    const attach = async (options: TerminalOpen) => {
      try {
        const opened = await source.open(options)
        if (this.bindings.get(identity) !== target || (receipt && receipt.id !== opened.id))
          throw new Error("terminal.session_missing")
        if (!receipt)
          this.known.update((sessions) => [
            ...sessions,
            { id: opened.id, target, reading: false, completed: false },
          ])
        receipt = opened
        return opened
      } catch (error) {
        if (receipt && error instanceof Error && error.message === "terminal.session_missing")
          this.ended(target, receipt.id)
        if (!receipt && this.bindings.get(identity) === target) this.bindings.delete(identity)
        throw error
      } finally {
        flight = undefined
      }
    }
    // The wrapped object is also the generation token for close, exit and hidden polls.
    const target: TerminalRequest = {
      ...source,
      open: (options) => {
        if (this.bindings.get(identity) !== target)
          return Promise.reject(new Error("terminal.session_missing"))
        if (receipt && !options.resumeOnly) return Promise.resolve(receipt)
        flight ??= attach(options)
        return flight
      },
    }
    return target
  }
  open() {
    this.navigation++
    if (this.known().length) this.chooser.set(true)
    else this.show(this.shell)
  }
  hide() {
    this.navigation++
    this.current.set(null)
  }
  ended(target: TerminalRequest, id: number) {
    const session = this.find(target)
    if (session?.target !== target || session.id !== id) return
    this.bindings.delete(terminalIdentity(target))
    if (this.current()?.target === target) this.hide()
    this.known.update((sessions) => sessions.filter((item) => item !== session))
  }
  exited(target: TerminalRequest, id: number, code: number, canceled = false) {
    const session = this.find(target)
    if (session?.target !== target || session.id !== id || session.completed) return
    session.completed = true
    this.known.update((sessions) => [...sessions])
    target.onExit?.(code, canceled)
  }
  needsObservation() {
    return this.known().some((session) => session.target.observeWhileHidden &&
      !session.completed && this.current()?.target !== session.target)
  }
  tick() {
    for (const session of this.known()) {
      if (
        !session.target.observeWhileHidden ||
        session.completed ||
        session.reading ||
        this.current()?.target === session.target
      )
        continue
      session.reading = true
      // A cursor past the last frame returns the exit status without copying terminal output.
      void session.target.channel
        .read(session.id, Number.MAX_SAFE_INTEGER)
        .then(({ code, canceled }) => {
          if (code !== null) this.exited(session.target, session.id, code, canceled)
        })
        .catch((error) => {
          if (error instanceof Error && error.message === "terminal.session_missing")
            this.ended(session.target, session.id)
        })
        .finally(() => {
          session.reading = false
        })
    }
  }
  dispose() {
    this.disposed = true
    this.bindings.clear()
    this.known.set([])
    this.chooser.set(false)
    this.hide()
  }
}
