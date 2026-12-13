import { cleanup, openUrl, signal, Text, View } from "nsh"
import { Button, Terminal, type TerminalRef } from "nsh/base"
import { BackendError, type Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { nativeTerminalChannel } from "../../components/Terminal/Provider"
import { TerminalSession } from "../../components/Terminal/Session"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Action, button, confirm, font } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { locale, registerMessages, t } from "../../lang"
import { terminalFamily } from "../../store/Editor"
import type { Operations } from "./Wire"

registerMessages("sdkmanSetup", {
  notFound: ["not found", "未检测到"],
  instructions: ["To install SDKMAN, click the install button to proceed",
    "如需安装 SDKMAN, 可点击安装按钮进行安装"],
  confirmation: ["Install Bash with Homebrew, then run the SDKMAN installer from sdkman.io? The installer may update your shell profiles.",
    "通过 Homebrew 安装 Bash，然后运行 sdkman.io 的 SDKMAN 安装程序？安装程序可能更新你的 shell 配置文件。"],
})

type Phase = "idle" | "confirming" | "opening" | "running" | "finished" | "closing"

class SetupTask {
  readonly phase = signal<Phase>("idle")
  readonly revision = signal(0)
  readonly diagnostic = signal("")
  readonly exit = signal<number | null>(null)
  private output = ""
  private session?: TerminalSession
  private display?: TerminalRef

  constructor(private readonly client: ModuleClient<Installation, Operations>,
    private readonly sessions: TerminalSessions) {}

  visible = () => !["idle", "confirming"].includes(this.phase())
  pending = () => this.phase() !== "idle"

  async start() {
    if (this.pending()) return
    if (this.sessions.known().some(s => !s.completed && s.target.namespace === "sdkman")) {
      notify("busy")
      return
    }
    this.phase.set("confirming")
    try {
      if (!await confirm("SDKMAN", t("sdkmanSetup.confirmation"))) {
        this.phase.set("idle")
        return
      }
    } catch (error) {
      this.phase.set("idle")
      fail(error)
      return
    }
    this.output = ""
    this.exit.set(null)
    this.diagnostic.set("")
    const session = new TerminalSession({
      namespace: "sdkman",
      key: "sdkman-setup",
      title: () => "SDKMAN",
      open: options => this.client.specific("installManager", { ...options, confirmed: !options.resumeOnly }),
      channel: nativeTerminalChannel,
    }, {
      opened: () => this.phase.set("running"),
      focus: () => this.display?.focus(),
      reset: () => { this.output = ""; this.display?.reset() },
      output: text => {
        this.output = (this.output + text).slice(-65536)
        this.display?.write(text)
      },
      drained: (_id, code) => {
        this.exit.set(code)
        this.phase.set("finished")
      },
      ended: () => {
        const recheck = this.exit() !== null
        session.detach()
        this.session = undefined
        if (recheck) this.revision.set(this.revision() + 1)
        this.phase.set("idle")
      },
      disconnected: (error, stage) => {
        this.diagnostic.set(error instanceof Error ? error.message : String(error))
        if (stage === "read") {
          this.phase.set("running")
        } else {
          if (error instanceof BackendError && error.code === "superseded")
            this.revision.set(this.revision() + 1)
          this.phase.set("finished")
        }
      },
    })
    this.session = session
    this.phase.set("opening")
    void session.attach(false)
  }

  async finish() {
    const phase = this.phase()
    if (phase !== "finished" && phase !== "running") return
    const session = this.session
    if (!session?.ready()) {
      session?.detach()
      this.session = undefined
      this.phase.set("idle")
      return
    }
    this.phase.set("closing")
    await session.end()
    if (this.session === session && this.phase() === "closing") {
      this.diagnostic.set(session.error())
      this.phase.set(phase)
    }
  }

  bind(view: TerminalRef) {
    this.display = view
    if (this.output) view.write(this.output)
    return () => { if (this.display === view) this.display = undefined }
  }

  write(data: string) { this.session?.write(data) }
  resize(cols: number, rows: number) { this.session?.resize({ cols, rows }) }
}

const setupTasks = new WeakMap<TerminalSessions, SetupTask>()
export function setupTask(client: ModuleClient<Installation, Operations>, sessions: TerminalSessions) {
  let task = setupTasks.get(sessions)
  if (!task) {
    task = new SetupTask(client, sessions)
    setupTasks.set(sessions, task)
  }
  return task
}

export function MissingSdkman(p: { task: SetupTask }) {
  const link = <Button testID="sdkman-website" accessibilityLabel="SDKMAN"
    onPress={() => void openUrl("https://sdkman.io/").catch(fail)} class="focus-visible:outline">
    <Text class="font-mono text-sm text-primary">SDKMAN</Text>
  </Button>
  return <View class="flex-1 p-5" testID="sdkman-missing">
    <View class="flex-row items-center gap-1 h-6">
      <If when={locale() === "en"} else={<>
        <Text class={font + " font-mono"}>{t("sdkmanSetup.notFound")}</Text>{link}
      </>}>
        {link}<Text class={font + " font-mono"}>{t("sdkmanSetup.notFound")}</Text>
      </If>
    </View>
    <Text class={font + " font-mono leading-6"}>{t("sdkmanSetup.instructions")}</Text>
    <View class="mt-5 self-start">
      <Button testID="sdkman-install-manager" accessibilityLabel={t("install")} disabled={p.task.pending()}
        class={button + " h-8 px-[15px] border border-primary bg-primary hover:bg-primary-hover"}
        onPress={() => void p.task.start()}>
        <Text class="text-sm text-primary-foreground">{t("install")}</Text>
      </Button>
    </View>
  </View>
}

export function SetupTerminal(p: { task: SetupTask }) {
  let detach: (() => void) | undefined
  cleanup(() => detach?.())
  return <View class="flex-1 min-h-0 overflow-hidden">
    <View class="flex-1 min-h-0 p-5">
      <If when={p.task.diagnostic()}><Text class="text-sm text-destructive">{p.task.diagnostic()}</Text></If>
      <Terminal testID="sdkman-setup-terminal" accessibilityLabel={t("terminal")}
        class="flex-1 min-h-0 bg-card" cursorClass="bg-foreground/60" scrollback={3000}
        fontFamily={terminalFamily()} fontSize={14} lineHeight={17}
        ref={view => { detach?.(); detach = p.task.bind(view) }}
        onData={({data}) => p.task.write(data)} onResize={({cols, rows}) => p.task.resize(cols, rows)} />
    </View>
    <View class="h-[69px] border-t border-border flex-row items-center gap-3 px-5">
      <Action id="sdkman-setup-end" primary={p.task.phase() === "finished"}
        label={t(p.task.phase() === "finished" ? "confirm" : "cancel")}
        disabled={!["running", "finished"].includes(p.task.phase())}
        onPress={() => void p.task.finish()} />
      <If when={p.task.exit() !== null && p.task.exit() !== 0}>
        <Text class="text-sm text-destructive">{t("terminalExit", {code: p.task.exit() ?? 1})}</Text>
      </If>
    </View>
  </View>
}
