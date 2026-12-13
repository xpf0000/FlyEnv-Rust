import { signal } from "nsh"
import { BackendError, type Installation } from "../../../bridge"
import { ModuleClient } from "../../../bridge/ModuleClient"
import { nativeTerminalChannel as channel } from "../../../components/Terminal/Provider"
import { TerminalSession } from "../../../components/Terminal/Session"
import { confirm } from "../../../components/UI"
import { fail, notify } from "../../../core/Notification"
import { registerMessages, t } from "../../../lang"
import type { ManagerAction, ManagerSource, ManagerStatus, ManagerTool, Operations } from "../Wire"

registerMessages("nodeVersions", {
  current: ["Current", "当前使用"],
  state: ["State", "是否安装"],
  official: ["Official", "官方"],
  installation: ["Installation", "安装方式"],
  set: ["Set as default", "设为默认"],
  failed: ["Command exited with code {code}", "命令退出码 {code}"],
  refresh: ["Could not refresh the list. Refresh manually.", "列表刷新失败，请手动刷新。"],
  deactivate: ["MacPorts will deactivate libuuid before installing {tool}. Other software may depend on it. Continue?",
    "MacPorts 安装 {tool} 前会停用 libuuid，其他软件可能依赖它。是否继续？"],
  script: ["Download and run the official installer? It may change your shell profiles.",
    "下载并运行官方安装脚本？此操作可能修改终端配置。"],
  reconnect: ["Reconnect", "重新连接"],
  ok: ["OK", "确定"],
  occupied: ["Installation directory already exists", "安装目录已存在"],
  downloadFailed: ["Download failed", "下载失败"],
  bound: ["Remove this version from PATH before uninstalling.", "请先从环境变量中移除此版本，再卸载。"],
  external: ["Selected in the original FlyEnv. Change it there.", "此版本由原版 FlyEnv 选中，请在原版中更改。"],
  canceling: ["Stopping…", "正在停止…"],
})

export const client = new ModuleClient<Installation, Operations>("node")
export const message = (e: unknown) => e instanceof Error ? e.message : String(e)
type Command = { action: ManagerAction; version: string; source: ManagerSource }
type Phase = "idle" | "starting" | "running" | "closing" | "unknown" | "finished"
type Display = { write(data: string): void; reset(): void; focus(): void }

function description(tool: ManagerTool, cmd: Command) {
  const { action, source, version } = cmd
  if (action !== "installTool") {
    const operation = action === "default" && tool === "nvm" ? "alias default" : action
    return tool + " " + operation + " " + version
  }
  if (source === "brew") return "brew install --verbose " + tool
  if (source === "port") return t("nodeVersions.deactivate", { tool }) +
    "\nport -f deactivate libuuid\nport clean -v " + tool + "\nport install -v " + tool
  return t("nodeVersions.script") + "\n" + (tool === "fnm" ? "https://fnm.vercel.app/install"
    : "https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.4/install.sh")
}

// Each manager owns its PTY and bounded transcript, including while another
// segment is selected. A failed read can only resume the original command.
export class Manager {
  readonly status = signal<ManagerStatus | null>(null)
  readonly source = signal<ManagerSource>("shell")
  readonly search = signal("")
  readonly error = signal("")
  readonly phase = signal<Phase>("idle")
  readonly loading = signal(false)
  readonly canceling = signal(false)
  readonly visible = () => this.phase() !== "idle"
  readonly busy = () => this.visible() || this.loading()
  private terminal?: TerminalSession
  private display?: Display
  private transcript = ""
  private id?: number
  private command?: Command
  private retryClose?: () => Promise<void>
  private timeout?: ReturnType<typeof setTimeout>
  private disposed = false
  private confirming = false
  constructor(readonly tool: ManagerTool, private refreshInstalled: () => Promise<boolean>) {}

  refresh = async (afterExit = false) => {
    if (this.disposed || this.loading() || (!afterExit && this.visible())) return
    this.loading.set(true)
    try {
      const status = await client.specific("managerStatus", { tool: this.tool })
      if (!this.disposed) {
        this.status.set(status)
        if (!afterExit) this.error.set("")
      }
    } catch (error) {
      if (!this.disposed) this.error.set([afterExit ? this.error() : "", message(error)].filter(Boolean).join("\n"))
    } finally { this.loading.set(false) }
  }

  run = async (action: ManagerAction, version = "") => {
    if (this.busy() || this.confirming || !this.status()) return
    const source = action === "installTool" ? this.source() : "shell"
    const command = { action, version, source } as Command
    this.confirming = true
    try {
      if (!await confirm(this.tool, description(this.tool, command)) || this.disposed || this.busy()) return
      this.command = command
      this.connect(false)
    } catch (error) { fail(error) }
    finally { this.confirming = false }
  }

  private connect(resume: boolean) {
    const command = this.command!
    const tool = this.tool
    this.terminal?.detach()
    this.transcript = ""
    this.display?.reset()
    this.error.set("")
    this.phase.set("starting")
    const session = new TerminalSession({
      namespace: "node", key: tool, title: () => tool, channel,
      open: size => client.specific("managerOpen", {
        tool, ...command, ...size, confirmed: !size.resumeOnly,
        deactivateLibuuid: command.source === "port",
      }),
    }, {
      opened: id => {
        if (this.disposed) { void channel.close(id).catch(fail); return }
        this.id = id
        this.phase.set("running")
        if (this.canceling()) this.interrupt(id)
      },
      focus: () => this.display?.focus(),
      reset: () => { this.transcript = ""; this.display?.reset() },
      output: data => {
        this.transcript = (this.transcript + data).slice(-65536)
        this.display?.write(data)
      },
      disconnected: (error, stage) => {
        if (this.disposed) return
        clearTimeout(this.timeout)
        const unknown = stage === "read" || !(error instanceof BackendError) ||
          ["native_error", "worker"].includes(error.code)
        this.error.set(message(error))
        this.canceling.set(false)
        this.phase.set(unknown ? "unknown" : "finished")
      },
      drained: (id, code, canceled, problem) => void this.finish(id, code, canceled, problem),
    })
    this.terminal = session
    void session.attach(resume)
  }

  private async finish(id: number, code?: number, canceled = false, problem?: string) {
    if (this.disposed || this.phase() === "closing") return
    clearTimeout(this.timeout)
    this.phase.set("closing")
    this.terminal?.detach()
    this.retryClose = undefined
    try {
      const receipt = await channel.close(id)
      code ??= receipt.code ?? undefined
      canceled ||= receipt.canceled
      problem ??= receipt.postprocessError
    } catch (error) {
      if (message(error) !== "terminal.session_missing") {
        this.retryClose = () => this.finish(id, code, canceled, problem)
        this.error.set(message(error))
        this.phase.set("unknown")
        return
      }
    }
    if (this.disposed) return
    this.id = undefined
    this.error.set(problem || (code !== 0 && !canceled
      ? t("nodeVersions.failed", { code: code ?? "?" }) : ""))
    const op = this.command?.action
    if (op === "install" || op === "uninstall") {
      if (!await this.refreshInstalled().catch(() => false)) notify("nodeVersions.refresh", undefined, true)
    }
    this.canceling.set(false)
    if (canceled && !problem) this.dismiss()
    else {
      if (op === "installTool") await this.refresh(true)
      this.phase.set("finished")
    }
  }

  private interrupt(id: number) {
    void channel.write(id, "\x03").catch(error => {
      if (this.phase() === "running") this.error.set(message(error))
    })
    this.timeout = setTimeout(() => {
      if (this.phase() === "running" && this.id === id) void this.finish(id)
    }, 1200)
  }
  private dismiss() {
    this.canceling.set(false)
    this.command = undefined
    this.terminal?.detach()
    this.terminal = undefined
    this.transcript = ""
    this.error.set("")
    this.phase.set("idle")
    void this.refresh()
  }
  end = () => {
    if (this.phase() === "unknown") {
      if (this.retryClose) void this.retryClose()
      else this.connect(true)
    } else if (this.phase() === "finished") this.dismiss()
    else if (!this.canceling() && this.phase() !== "closing") {
      this.canceling.set(true)
      if (this.id !== undefined) this.interrupt(this.id)
    }
  }
  bind(view: Display) {
    this.display = view
    if (this.transcript) view.write(this.transcript)
    if (this.terminal?.ready()) view.focus()
    return () => { if (this.display === view) this.display = undefined }
  }
  write(data: string) { this.terminal?.write(data) }
  resize(cols: number, rows: number) { this.terminal?.resize({ cols, rows }) }
  dispose() {
    this.disposed = true
    clearTimeout(this.timeout)
    this.terminal?.detach()
  }
}
