import { cleanup, signal, Text, View } from "nsh"
import { Terminal, type TerminalRef } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { nativeTerminalChannel } from "../../components/Terminal/Provider"
import { TerminalSession } from "../../components/Terminal/Session"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Action } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { terminalFamily } from "../../store/Editor"
import type { RustupAction, RustupActions } from "./RustupPage"
import type { Operations } from "./Wire"

type Phase = "idle" | "opening" | "running" | "finished" | "closing"

function commandLine(action: RustupAction): string {
  switch (action.action) {
    case "bootstrap": return "curl -q --proto '=https' --proto-redir '=https' --tlsv1.2 -sSf https://sh.rustup.rs | /bin/sh"
    case "install":
    case "uninstall": return `rustup ${action.action} ${action.version}`
    case "default": return `rustup default ${action.id}`
    case "addTarget":
    case "removeTarget":
      return `rustup target ${action.action === "addTarget" ? "add" : "remove"} ${action.target} --toolchain ${action.id}`
  }
}

export function createRustupActions(_sessions: TerminalSessions, client: ModuleClient<Installation, Operations>,
  refreshInstalled: () => Promise<boolean>,
): RustupActions {
  const phase = signal<Phase>("idle")
  const error = signal("")
  const exit = signal<number | null>(null)
  let session: TerminalSession | undefined
  let view: TerminalRef | undefined
  let logs = ""
  let disposed = false

  function start(action: RustupAction, refresh: () => Promise<void>) {
    if (disposed || phase() !== "idle") return
    error.set("")
    exit.set(null)
    logs = ""
    const command = "$ " + commandLine(action) + "\r\n"
    const update = () => {
      void refresh().catch(fail)
      if (action.action === "install" || action.action === "uninstall") void refreshInstalled().catch(fail)
    }
    const terminal = new TerminalSession({
      namespace: "rust",
      key: JSON.stringify(action),
      title: () => "Rustup",
      channel: nativeTerminalChannel,
      open: size => client.specific("rustupOpen", { ...action, ...size, confirmed: !size.resumeOnly }),
    }, {
      opened: id => {
        if (disposed) {
          void nativeTerminalChannel.close(id).catch(fail)
          return
        }
        if (!logs) {
          logs = command
          view?.write(command)
        }
        phase.set("running")
      },
      focus: () => view?.focus(),
      reset: () => { logs = command; view?.reset(); view?.write(command) },
      output: bytes => {
        logs = (logs + bytes).slice(-65536)
        view?.write(bytes)
      },
      drained: (_id, code) => {
        exit.set(code)
        phase.set("finished")
        update()
      },
      ended: () => {
        terminal.detach()
        session = undefined
        if (exit() !== null) update()
        phase.set("idle")
      },
      disconnected: (issue, stage) => {
        error.set(issue instanceof Error ? issue.message : String(issue))
        phase.set(stage === "open" ? "finished" : "running")
      },
    })
    session = terminal
    phase.set("opening")
    void terminal.attach(false)
  }

  async function end() {
    const before = phase()
    if (before !== "finished" && before !== "running") return
    const terminal = session
    if (!terminal?.ready()) {
      terminal?.detach()
      session = undefined
      phase.set("idle")
      return
    }
    phase.set("closing")
    await terminal.end()
    if (session === terminal && phase() === "closing") {
      error.set(terminal.error())
      phase.set(before)
    }
  }

  function TerminalView() {
    let attached: TerminalRef | undefined
    cleanup(() => { if (view === attached) view = undefined })
    return <View class="flex-1 min-h-0">
      <View class="flex-1 min-h-0 p-5">
        <If when={error()}><Text class="text-sm text-destructive">{error()}</Text></If>
        <Terminal testID="rustup-task-terminal" accessibilityLabel={t("terminal")} scrollback={3000}
          class="flex-1 min-h-0 bg-card" cursorClass="bg-foreground/60"
          fontFamily={terminalFamily()} fontSize={14} lineHeight={17}
          ref={ref => {
            if (ref === attached) return
            attached = view = ref
            if (logs) ref.write(logs)
          }}
          onData={({data}) => session?.write(data)}
          onResize={({cols, rows}) => session?.resize({cols, rows})} />
      </View>
      <View class="h-[69px] border-t border-border flex-row items-center gap-3 px-5">
        <Action id="rustup-task-end" primary={phase() === "finished"}
          label={t(phase() === "finished" ? "rustup.installConfirm" : "cancel")}
          disabled={phase() !== "running" && phase() !== "finished"}
          onPress={() => void end()} />
        <If when={exit() !== null && exit() !== 0}>
          <Text class="text-sm text-destructive">{t("terminalExit", {code: exit() ?? 1})}</Text>
        </If>
      </View>
    </View>
  }

  return {
    busy: () => phase() !== "idle",
    view: () => <If when={phase() !== "idle"}><TerminalView /></If>,
    start,
    dispose: () => {
      disposed = true
      session?.detach()
      view = undefined
    },
  }
}
