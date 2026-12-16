import { cleanup, signal, Text, View } from "nsh"
import { Button, Terminal, type TerminalRef } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { nativeTerminalChannel } from "../../components/Terminal/Provider"
import { TerminalSession } from "../../components/Terminal/Session"
import { button } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { terminalFamily } from "../../store/Editor"
import type { Change } from "./Wire"
import type { Operations } from "./Wire"

type Phase = "idle" | "opening" | "running" | "finished" | "closing"

type Request = Pick<Change, "target" | "action" | "name">
export function commandLine(request: Request) {
  const folder = request.target.bin.slice(0, request.target.bin.lastIndexOf("/")).replace(/["$`\\]/g, c => "\\" + c)
  return 'cd "' + folder + '" && ./ollama ' + (request.action === "pull" ? "pull " : "rm ") + request.name
}

export function createTask(client: ModuleClient<Installation, Operations>) {
  const phase = signal<Phase>("idle")
  const error = signal("")
  const exit = signal<number | null>(null)
  let session: TerminalSession | undefined
  let view: TerminalRef | undefined
  let logs = ""
  let disposed = false

  function start(action: Request, refresh: () => Promise<void>) {
    if (disposed || phase() !== "idle") return
    error.set("")
    exit.set(null)
    logs = ""
    const command = "$ " + commandLine(action) + "\r\n"
    const update = () => {
      void refresh().catch(fail)
    }
    const terminal = new TerminalSession({
      namespace: "ollama",
      key: JSON.stringify(action),
      title: () => "Ollama",
      channel: nativeTerminalChannel,
      open: size => client.specific("modelOpen", { ...action, ...size }),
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
      },
      ended: () => {
        terminal.detach()
        session = undefined
        update()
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
        <Terminal testID="ollama-task-terminal" accessibilityLabel={t("terminal")} scrollback={3000}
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
        <Button testID="ollama-task-end" accessibilityLabel={t(phase() === "finished" ? "ollama.confirm" : "cancel")}
          class={button + " h-8 px-[15px] border disabled:opacity-50 " +
            (phase() === "finished" ? "border-primary bg-primary" : "border-border bg-card")}
          disabled={phase() !== "running" && phase() !== "finished"}
          onPress={() => void end()}>
          <Text class={phase() === "finished" ? "text-sm text-primary-foreground" : "text-sm text-foreground"}>
            {t(phase() === "finished" ? "ollama.confirm" : "cancel")}
          </Text>
        </Button>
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
