import { cleanup, signal, Text, View } from "nsh"
import { Terminal, type TerminalRef } from "nsh/base"
import { nativeTerminalChannel, type TerminalRequest } from "./Provider"
import { TerminalSession } from "./Session"
import { Action } from "../UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { terminalFamily } from "../../store/Editor"

type Phase = "idle" | "opening" | "running" | "finished" | "closing"

// Setup owns the poller, while the active tab owns only a view of its output.
export function createManagedTask(
  namespace: string, current: () => boolean, title: () => string, key: string, testID: string,
) {
  const phase = signal<Phase>("idle")
  const reconnect = signal(false)
  const diagnostic = signal("")
  let session: TerminalSession | undefined
  let display: TerminalRef | undefined
  let buffer = ""
  let cancelOpening = false
  let after: (() => void) | undefined

  function release(refresh: boolean) {
    const done = after
    after = undefined
    session?.detach()
    session = undefined
    buffer = ""
    phase.set("idle")
    if (refresh && current()) done?.()
  }

  async function finish(confirm: boolean) {
    if (!current() || phase() === "idle" || phase() === "closing") return
    if (phase() === "opening") {
      cancelOpening = true
      return
    }
    const active = session
    if (!active) return release(confirm)
    const previous = phase()
    phase.set("closing")
    await active.end()
    if (!current() || active !== session) return
    if (phase() === "closing") {
      diagnostic.set(active.error())
      phase.set(previous)
    }
  }

  function start(open: TerminalRequest["open"], refresh: () => void, refreshWhen: "confirmed" | "finished" = "confirmed") {
    if (!current() || phase() !== "idle") return false
    after = refreshWhen === "confirmed" ? refresh : undefined
    cancelOpening = false
    reconnect.set(false)
    diagnostic.set("")
    buffer = ""
    const mine = () => current() && session === active
    confirmed = false
    const active = new TerminalSession({
      namespace, key, channel: nativeTerminalChannel, open, title,
    }, {
      opened: token => {
        if (!mine()) { void nativeTerminalChannel.close(token).catch(fail); return }
        phase.set("running")
        if (cancelOpening) void finish(false)
      },
      reset: () => { if (mine()) { buffer = ""; display?.reset() } },
      focus: () => { if (mine()) display?.focus() },
      output: chunk => {
        if (!mine()) return
        buffer = (buffer + chunk).slice(-65536)
        display?.write(chunk)
      },
      drained: (_token, code, canceled, error) => {
        if (!mine()) return
        if (error || active.error() || code !== 0) diagnostic.set(error || active.error() || t(canceled ? "terminalCanceled" : "terminalExit", { code }))
        phase.set("finished")
        if (refreshWhen === "finished") refresh()
      },
      ended: () => { if (mine()) release(confirmed) },
      disconnected: (err, stage) => {
        if (!mine()) return
        diagnostic.set(err instanceof Error ? err.message : t("operationFailed"))
        if (stage === "read" || (active.ready() && diagnostic() !== "terminal.session_missing")) {
          reconnect.set(true)
          phase.set("running")
        } else {
          active.detach()
          session = undefined
          if (cancelOpening) release(false)
          else phase.set("finished")
        }
      },
    })
    session = active
    phase.set("opening")
    void active.attach(false)
    return true
  }
  let confirmed = false
  function acknowledge() {
    if (phase() === "finished") { confirmed = true; void finish(true) }
  }
  function resume() {
    if (!current() || phase() !== "running" || !reconnect() || !session) return
    reconnect.set(false)
    diagnostic.set("")
    phase.set("opening")
    void session.attach(true)
  }
  function Display() {
    let local: TerminalRef | undefined
    cleanup(() => { if (local === display) display = undefined })
    return <View class="flex-1 min-h-0">
      <If when={diagnostic()}><Text class="text-sm text-destructive">{diagnostic()}</Text></If>
      <If when={reconnect()}><Action label={t("retry")} onPress={resume} /></If>
      <Terminal testID={testID} class="w-full flex-1 min-h-0 bg-card" scrollback={3000}
        accessibilityLabel={t("terminal")} cursorClass="bg-foreground/60"
        fontFamily={terminalFamily()} fontSize={14} lineHeight={17}
        ref={view => { if (display !== view && buffer) view.write(buffer); local = display = view }}
        onData={({ data }) => session?.write(data)}
        onResize={({ cols, rows }) => session?.resize({ cols, rows })} />
    </View>
  }
  return {
    succeeded: () => confirmed && !diagnostic(),
    active: () => phase() !== "idle", finished: () => phase() === "finished",
    start, cancel: () => void finish(false), confirm: () => acknowledge(),
    terminal: () => <Display />, dispose: () => release(false),
  }
}
