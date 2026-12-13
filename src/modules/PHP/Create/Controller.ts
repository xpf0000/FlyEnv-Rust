import { signal } from "nsh"
import { FlyEnv } from "flyenv-native"
import { BackendError, request, type Installation } from "../../../bridge"
import { ModuleClient } from "../../../bridge/ModuleClient"
import type { VersionPreferences } from "../../../core/Module/VersionPreferences"
import { fail } from "../../../core/Notification"
import { registerMessages, t } from "../../../lang"
import { nativeTerminalChannel, type TerminalChannel } from "../../../components/Terminal/Provider"
import { TerminalSession } from "../../../components/Terminal/Session"
import type { CreationRequest, Operations } from "../Wire"
import { frameworks } from "./Frameworks"

registerMessages("phpCreate", {
  title: ["New Project", "新建项目"],
  root: ["Document Root Directory", "Document Root Directory"],
  php: ["PHP Version", "PHP版本"],
  composer: ["Composer Version", "Composer版本"],
  version: ["Framework Version", "框架版本"],
  select: ["Select", "Select"],
  system: ["Versions set using environment variables", "使用环境变量设定版本"],
  createHost: ["Create Host", "创建站点"],
  ok: ["OK", "确定"],
  reconnect: ["Reconnect", "重新连接"],
  failed: ["Composer exited with code {code}", "Composer 退出，状态码 {code}"],
})

type Form = Pick<CreationRequest, "dir" | "framework" | "composer" | "php" | "version">
type Phase = "form" | "starting" | "running" | "closing" | "unknown" | "failed" | "created"
type Display = { write(data: string): void; reset(): void; focus(): void }
type Runtime = "php" | "composer"
type Host = { root: string; nginxRewrite: string }
const form = (framework = ""): Form => ({ framework, php: "", composer: "", dir: "", version: "" })
const message = (error: unknown) => error instanceof Error ? error.message : String(error)
const client = new ModuleClient<Installation, Operations>("php")

export interface CreationProvider {
  choose(): Promise<string | null>
  installed(module: Runtime): Promise<Installation[]>
  open(args: CreationRequest): Promise<{ id: number; resumed: boolean; pid: number | null }>
  retry(args: CreationRequest): Promise<boolean>
  channel: TerminalChannel
}

const native: CreationProvider = {
  choose: () => FlyEnv.chooseCreationDirectory("php"),
  async installed(module) {
    const preferences = await request<VersionPreferences>(module + "Preferences.get")
    const report = await new ModuleClient(module).scanReport(preferences.dirs, false)
    if (report.error) throw report.error
    return report.items
  },
  open: args => client.specific("createProject", args),
  retry: args => client.specific("retryPublication", args),
  channel: nativeTerminalChannel,
}

// Both entry points share one submission. Only the terminal display belongs
// to the current dialog. Its lifetime never controls the Composer process.
export class Creation {
  readonly visible = signal(false)
  readonly draft = signal(form())
  readonly phase = signal<Phase>("form")
  readonly error = signal("")
  readonly choosing = signal(false)
  readonly canceling = signal(false)
  readonly php = signal<Installation[]>([])
  readonly composer = signal<Installation[]>([])
  readonly busy = () => ["starting", "running", "closing", "unknown"].includes(this.phase())
  readonly ready = () => !!this.draft().dir && !!this.draft().version && !this.choosing()
  private session?: TerminalSession
  private view?: Display
  private transcript = ""
  private revision = 0
  private id?: number
  private retryClose?: () => Promise<void>
  private publicationFailed = false

  constructor(private readonly provider: CreationProvider = native) {}

  open = (name: string) => {
    if (this.busy() || this.phase() !== "form") {
      this.visible.set(true)
      return
    }
    if (!Object.hasOwn(frameworks, name)) return
    const draft = this.draft()
    if (draft.framework !== name) {
      const valid = frameworks[name].list.some(v => v.version === draft.version)
      this.draft.set({ ...draft, framework: name, version: valid ? draft.version : "" })
    }
    this.visible.set(true)
    this.error.set("")
    const revision = ++this.revision
    for (const kind of ["php", "composer"] as const) {
      this[kind].set([])
      void this.provider.installed(kind).then(items => {
        if (revision === this.revision) this[kind].set(items)
      }, error => { if (revision === this.revision) fail(error) })
    }
  }
  change = (patch: Partial<Form>) => {
    if (this.phase() === "form") this.draft.update(row => ({ ...row, ...patch }))
  }
  choose = async () => {
    if (this.choosing() || this.phase() !== "form") return
    const revision = this.revision
    this.choosing.set(true)
    try {
      const path = await this.provider.choose()
      if (path && revision === this.revision) this.change({ dir: path })
    } catch (error) {
      if (revision === this.revision) fail(error)
    } finally { this.choosing.set(false) }
  }
  hide = () => {
    this.visible.set(false)
    // Title close and Escape preserve ProjectSetup.form.PHP. Keep a failed
    // publication resumable until the user explicitly cancels or completes it.
    if (!this.busy() && !this.publicationFailed) {
      const draft = this.draft()
      this.reset()
      this.draft.set(draft)
    }
  }
  private reset() {
    this.revision++
    this.retryClose = undefined
    this.id = undefined
    this.publicationFailed = false
    this.session?.detach()
    this.session = undefined
    this.transcript = ""
    this.error.set("")
    this.phase.set("form")
    this.canceling.set(false)
    this.draft.set(form())
  }
  bind(view: Display) {
    this.view = view
    if (this.transcript) view.write(this.transcript)
    return () => { if (this.view === view) this.view = undefined }
  }
  write(data: string) { this.session?.write(data) }
  resize(cols: number, rows: number) { this.session?.resize({ cols, rows }) }

  private interrupt(id: number, revision: number) {
    void this.provider.channel.write(id, "\x03").catch(error => {
      if (revision !== this.revision || this.phase() !== "running") return
      this.canceling.set(false)
      this.error.set(message(error))
      if (!this.visible()) fail(error)
    })
  }
  private async publish(revision: number) {
    this.phase.set("closing")
    try {
      const success = await this.provider.retry({
        ...this.draft(), confirmed: true, cols: 80, rows: 24, resumeOnly: false,
      })
      if (revision !== this.revision) return
      this.publicationFailed = false
      if (success) {
        this.error.set("")
        this.phase.set("created")
      } else {
        // Composer produced no staging directory. There is no merge to resume.
        this.phase.set("failed")
        this.submit()
      }
    } catch (error) {
      if (revision !== this.revision) return
      this.error.set(message(error))
      this.phase.set("failed")
      if (!this.visible()) fail(error)
    }
  }
  submit = () => {
    const resume = this.phase() === "unknown"
    if (!this.ready() || (this.busy() && !resume)) return
    if (this.phase() === "created") return
    if (this.retryClose) {
      void this.retryClose()
      return
    }
    const form = this.draft()
    const revision = ++this.revision
    if (this.publicationFailed) {
      void this.publish(revision)
      return
    }
    this.id = undefined
    this.session?.detach()
    this.view?.reset()
    this.transcript = ""
    this.error.set("")
    this.phase.set("starting")
    const current = () => revision === this.revision
    const channel = this.provider.channel
    const session = new TerminalSession({
      namespace: "php", key: "create-project", title: () => form.framework, channel,
      open: size => this.provider.open({ ...form, ...size, confirmed: true }),
    }, {
      opened: id => {
        if (!current()) { void channel.close(id).catch(fail); return }
        this.id = id
        this.phase.set("running")
        if (this.canceling()) this.interrupt(id, revision)
      },
      focus: () => this.view?.focus(),
      output: data => {
        this.transcript = (this.transcript + data).slice(-65536)
        this.view?.write(data)
      },
      reset: () => { this.transcript = ""; this.view?.reset() },
      disconnected: (cause, stage) => {
        if (!current()) return
        const unknown = stage === "read" || !(cause instanceof BackendError) ||
          ["worker", "native_error"].includes(cause.code)
        this.error.set(message(cause))
        this.phase.set(unknown ? "unknown" : "failed")
        this.canceling.set(false)
        if (!this.visible()) fail(cause)
      },
      drained: (id, code, canceled, problem) => {
        if (!current()) return
        // The receipt is authoritative even when the subsequent close
        // response is lost. Reconnect must never submit the command again.
        const close = async () => {
          this.phase.set("closing")
          try { await channel.close(id) }
          catch (cause) {
            if (!current()) return
            if (message(cause) !== "terminal.session_missing") {
              this.error.set(message(cause))
              this.phase.set("unknown")
              this.canceling.set(false)
              return
            }
          }
          if (!current()) return
          this.retryClose = undefined
          session.detach()
          this.session = undefined
          this.id = undefined
          this.canceling.set(false)
          // A late Ctrl+C cannot undo a completed command or its file operations.
          if (canceled) {
            this.reset()
            this.visible.set(false)
            return
          }
          this.publicationFailed = !!problem
          const reason = problem || session.error() || (code ? t("phpCreate.failed", { code }) : "")
          this.error.set(reason)
          this.phase.set(reason ? "failed" : "created")
          if (reason && !this.visible()) fail(reason)
        }
        this.retryClose = close
        void close()
      },
    })
    this.session = session
    void session.attach(resume)
  }
  cancel = () => {
    if (!this.busy()) { this.visible.set(false); this.reset(); return }
    if (this.canceling() || this.phase() === "closing") return
    this.canceling.set(true)
    if (this.phase() === "unknown") this.submit()
    else if (this.phase() === "running" && this.id !== undefined) this.interrupt(this.id, this.revision)
  }
  site(): Host {
    const { framework, dir } = this.draft()
    const item = frameworks[framework]
    return { root: dir + (item.rootSuffix ? "/" + item.rootSuffix : ""), nginxRewrite: item.rewrite ?? "" }
  }
  dispose = () => {
    this.reset()
    this.view = undefined
    this.visible.set(false)
  }
}
