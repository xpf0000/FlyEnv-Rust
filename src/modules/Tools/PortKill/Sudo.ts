import { signal } from "nsh"
import type { TerminalRef } from "nsh/base"
import { BackendError } from "../../../bridge"
import type { TerminalChannel, TerminalOpen, TerminalOpened } from "../../../components/Terminal/Provider"
import { TerminalSession } from "../../../components/Terminal/Session"
import { t } from "../../../lang"
import type { PortStop } from "../Wire"

interface Runtime {
  channel: TerminalChannel
  open(stop: PortStop, options: TerminalOpen): Promise<TerminalOpened>
  warn(detail: string): void
}

export function createSudoKill(runtime: Runtime) {
  const visible = signal(false)
  const finished = signal(false)
  const closing = signal(false)
  let active: ReturnType<typeof task> | undefined

  function task(stop: PortStop, key: string) {
    let display: TerminalRef | undefined
    let opening: Promise<void> | undefined
    let ending: Promise<void> | undefined
    let opened = false
    let result: Error | true | undefined
    let resolve!: (value: boolean) => void
    let reject!: (error: Error) => void
    const operation = new Promise<boolean>((yes, no) => { resolve = yes; reject = no })

    function settle(reason?: unknown) {
      if (result !== undefined || closing()) return
      result = reason === undefined ? true : reason instanceof Error ? reason : Error(String(reason))
      display?.write(result === true ? "\r\n\x1b[32m" + t("success") + "\x1b[0m\r\n" : "\r\n" + result.message + "\r\n")
      finished.set(true)
    }
    const session = new TerminalSession({
      namespace: "tools", key: "port-kill", title: () => t("tools.toolPortKill"), channel: runtime.channel,
      async open(options) {
        try { return await runtime.open(stop, options) }
        catch (err) {
          if (options.resumeOnly || (err instanceof BackendError && err.code !== "native_error")) throw err
          // A dropped launch acknowledgement can hide a live sudo prompt.
          // Reconnect only to this selection. Never execute the command twice.
          try { return await runtime.open(stop, { ...options, resumeOnly: true }) }
          catch { throw err }
        }
      },
    }, {
      opened: () => { opened = true },
      ended: () => { opened = false },
      alreadyClosed: reason => reason instanceof BackendError && reason.code === "terminal"
        && reason.message === "terminal.session_missing",
      focus: () => display?.focus(),
      reset: () => display?.reset(),
      output: value => display?.write(value),
      disconnected: settle,
      drained: (_id, code, canceled, post) => settle(post || session.error() ||
        (canceled ? t("cancel") : code !== 0 ? t("terminalExit", { code }) : undefined)),
    })

    function attach(view: TerminalRef) {
      if (closing() || opening) return
      display = view
      opening = session.attach(false)
    }

    function close() {
      if (ending) return ending
      // Snapshot before any await. Closing the PTY can also complete a read.
      closing.set(true)
      const outcome = result ?? Error(t("cancel"))
      ending = (async () => {
        try {
          await opening
          await session.end()
          if (opened) runtime.warn(session.error())
        } finally {
          session.detach()
          display = undefined
          active = undefined
          visible.set(false)
          finished.set(false)
          closing.set(false)
          if (outcome === true) resolve(true)
          else reject(outcome)
        }
      })()
      return ending
    }
    return { attach, close, operation, key, session }
  }

  function run(stop: PortStop) {
    const pids = [...new Set(stop.pids)]
    const key = JSON.stringify([...pids].sort())
    if (active) return active.key === key ? active.operation : Promise.reject(Error("A sudo process stop is already running"))
    const valid = pids.filter(pid => {
      if (Number.isInteger(pid) && pid > 1 && pid <= 2147483647) return true
      runtime.warn("Invalid PID: " + pid)
      return false
    })
    if (!valid.length) return Promise.reject(Error("No valid process IDs"))
    active = task({ ...stop, pids: valid }, key)
    visible.set(true)
    return active.operation
  }
  return {
    visible, finished, closing, run,
    attach(view: TerminalRef) { active?.attach(view) },
    write(value: string) { if (!closing()) active?.session.write(value) },
    resize(cols: number, rows: number) { active?.session.resize({ cols, rows }) },
    close: () => active?.close(),
  }
}

export type SudoKill = ReturnType<typeof createSudoKill>
