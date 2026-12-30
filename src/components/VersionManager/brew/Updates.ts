import { signal } from "nsh"
import {
  BackendError, request, type CatalogOpen, type BrewCancel, type BrewSetupRequest, type BrewCleanupRequest, type BrewFormulaSnapshot,
  type BrewSelection, type BrewUpgradePreview, type BrewUpgradeRequest, type PackageRow, type RelatedInstall,
} from "../../../bridge"
import { fail, notice, notify, recordNotice, type Notice } from "../../../core/Notification"
import { registerMessages, t } from "../../../lang"
import { nativeTerminalChannel, type TerminalOpened, type TerminalRequest } from "../../Terminal/Provider"
import { TerminalSession } from "../../Terminal/Session"
import type { TerminalSessions } from "../../Terminal/Sessions"

registerMessages("brewTask", {
  ok: ["OK", "确定"],
  portSuccess: ["MacPorts operation succeeded.", "MacPorts 操作成功。"],
  portPartial: ["MacPorts completed, but extension setup failed. Check the logs.", "MacPorts 操作已完成，但扩展配置失败，请查看日志。"],
  fail: ["Fail", "操作失败"],
  logs: ["Logs", "查看日志"],
  checking: ["Checking Homebrew…", "正在检查 Homebrew…"],
  repairing: ["Repairing Homebrew formula…", "正在修复 Homebrew 配方…"],
  stopping: ["Stopping related services…", "正在停止相关服务…"],
  running: ["Running Homebrew…", "正在执行 Homebrew…"],
  refreshing: ["Refreshing installed versions…", "正在刷新安装清单…"],
  succeeded: ["Update succeeded. Complete related configuration and start services manually.", "更新成功，请手动完成相关配置并启动服务。"],
  related: ["Extensions", "扩展"],
  postprocessFailed: ["Homebrew completed, but a follow-up step failed. Check the logs.", "Homebrew 操作已完成，但后续步骤失败，请查看日志。"],
  cleaned: ["Homebrew operation succeeded.", "Homebrew 操作成功。"],
  failed: ["Update failed. Check logs.", "更新失败，请查看日志。"],
  refreshFailed: ["Update succeeded, but refreshing the lists failed. Refresh manually.", "更新成功，但列表刷新失败，请手动刷新。"],
  unknown: ["Result unknown. Do not repeat the operation.", "操作结果未知，请勿重复执行。"],
  manualStop: ["Stop these services before running Homebrew. {services}", "请先停止以下服务。{services}"],
  otherServices: ["Stop other Homebrew services before automatic cleanup.", "允许自动清理前，请先停止其他 Homebrew 服务。"],
  catalogChanged: ["The installation or running services changed. Refresh the list and confirm again.", "安装或运行中的服务已变化，请刷新列表并重新确认。"],
})

type Phase = "idle" | "checking" | "stopping" | "running" | "refreshing" |
  "succeeded" | "cleaned" | "failed" | "postprocessFailed" | "refreshFailed" | "unknown"

interface Owner {
  module: string
  relatedBin?: string
  related?(): Promise<boolean>
  warnSeries?: boolean
  installed(): Promise<boolean>
  catalog(succeeded: boolean): Promise<boolean>
}

interface Display {
  write(data: string): void
  reset(): void
  focus(): void
}

function detail(error: unknown) {
  if (error instanceof BackendError && ["manualStop", "otherServices", "catalogChanged"].includes(error.code))
    return t("brewTask." + error.code, { services: error.message })
  return error instanceof Error ? t(error.message) : String(error)
}

export function selection(row: PackageRow, snapshot: BrewFormulaSnapshot): BrewSelection {
  return { managerPath: snapshot.identity.bin, name: row.name, version: row.version, fingerprint: snapshot.fingerprint }
}

const controllers = new WeakMap<TerminalSessions, { brew: BrewUpdates; port: BrewUpdates }>()
export function packageUpdates(sessions: TerminalSessions) {
  let tasks = controllers.get(sessions)
  if (!tasks) {
    tasks = { brew: new BrewUpdates("brew"), port: new BrewUpdates("port") }
    controllers.set(sessions, tasks)
  }
  return tasks
}

// Shared by the version pages. A page attaches only the display. The PTY,
// log tail, input queue and independent refreshes stay with the operation.
export class BrewUpdates {
  constructor(private readonly source: "brew" | "port") {}

  readonly phase = signal<Phase>("idle")
  readonly preview = signal<BrewUpgradePreview | null>(null)
  readonly visible = signal(false)
  readonly relatedBin = signal("")
  readonly cancelRequested = signal(false)
  // The terminal already shows the command result. Keep exit codes in notices
  // and list warnings, separate from diagnostics produced outside the PTY.
  private readonly exitMessage = signal("")
  private readonly issue = signal("")
  readonly error = () => [this.exitMessage(), this.issue()].filter(Boolean).join("\n")
  private owner?: Owner
  private key = ""
  private terminal?: TerminalSession
  private display?: Display
  private logs = ""
  private sequence = 0
  private upgrade = false
  private setupId?: number
  private resumeSetup?: () => Promise<TerminalOpened>
  readonly installingBrew = signal(false)
  private readonly setupListeners = new Set<() => Promise<void>>()
  watchSetup(refresh: () => Promise<void>) {
    this.setupListeners.add(refresh)
    return () => { this.setupListeners.delete(refresh) }
  }
  setup(owner: Owner, chinese: boolean) {
    if (!this.busy()) this.launch(owner, { chinese })
  }

  busy() {
    return this.installingBrew() || ["checking", "stopping", "running", "refreshing", "unknown"].includes(this.phase()) || !!this.preview()
  }
  owns(module: string) {
    return this.owner?.module === module && (this.busy() || this.visible())
  }
  warnSeries() { return this.owner?.warnSeries }
  finished() {
    return ["succeeded", "cleaned", "failed", "postprocessFailed", "refreshFailed", "unknown"].includes(this.phase())
  }
  port() { return this.source === "port" }
  status() {
    if (this.catalogAction === "trust" && ["checking", "running"].includes(this.phase())) return "brewTask.repairing"
    if (this.port() && this.phase() === "cleaned") return "brewTask.portSuccess"
    if (this.port() && this.phase() === "postprocessFailed") return "brewTask.portPartial"
    return this.phase() === "failed" && !this.upgrade ? "brewTask.fail" : "brewTask." + this.phase()
  }
  bind(display: Display) {
    this.display = display
    if (this.logs) display.write(this.logs)
    // The source tab finishes its press after the new terminal ref is assigned.
    const focus = setTimeout(() => {
      if (this.display === display && this.terminal?.ready()) display.focus()
    }, 0)
    return () => {
      clearTimeout(focus)
      if (this.display === display) this.display = undefined
    }
  }
  write(data: string) { this.terminal?.write(data) }
  resize(cols: number, rows: number) { this.terminal?.resize({ cols, rows }) }
  diagnostic() { return this.issue() || this.terminal?.error() || "" }

  async prepare(owner: Owner, row: BrewSelection) {
    if (this.busy()) return
    if (this.visible()) this.dismiss()
    this.owner = owner
    this.relatedBin.set(owner.relatedBin ?? "")
    this.phase.set("checking")
    const token = ++this.sequence
    try {
      const preview = await request<BrewUpgradePreview>(owner.module + ".brewPrepare", row)
      if (token === this.sequence) this.preview.set(preview)
    } catch (error) {
      if (token === this.sequence) {
        this.decline()
        fail(detail(error))
      }
    } finally {
      if (token === this.sequence) this.phase.set("idle")
    }
  }
  // Previews belong to the drawer that requested them. A submitted
  // command keeps its own terminal and can be reattached after unmount.
  releasePreview(owner: Owner) {
    if (this.owner !== owner || this.visible() || this.finished()) return
    this.sequence++
    this.decline()
    this.phase.set("idle")
  }
  decline() {
    this.preview.set(null)
    this.relatedBin.set("")
    this.owner = undefined
  }
  confirm(keepOldVersions: boolean) {
    const preview = this.preview()
    if (!preview || !this.owner) return
    this.preview.set(null)
    this.launch(this.owner, { previewId: preview.previewId, keepOldVersions,
      unlinkConflicts: !!preview.snapshot.conflicts?.length })
    if (preview.targets.length) this.observeStops(this.owner.module, this.key)
  }
  private observeStops(module: string, key: string) {
    const pending = () => key === this.key && this.phase() === "checking"
    const poll = async () => {
      if (!pending()) return
      const stopping = await request<boolean>(module + ".brewStopping", { key } satisfies BrewCancel).catch(() => false)
      if (!pending()) return
      if (stopping) this.phase.set("stopping")
      else setTimeout(poll, 160)
    }
    setTimeout(poll, 160)
  }
  cleanup(owner: Owner, selection: BrewSelection) {
    if (!this.busy()) this.launch(owner, { selection })
  }
  installRelated(owner: Owner, managerPath: string, name: string) {
    if (!this.busy() && owner.relatedBin) this.launch(owner, { managerPath, name, bin: owner.relatedBin })
  }
  private lastResult?: Notice | null
  private catalogAction?: CatalogOpen["target"]["action"]
  change(owner: Owner, target: CatalogOpen["target"]) {
    if (!this.busy()) this.launch(owner, { target })
  }
  private launch(owner: Owner, action: { chinese: boolean } | { previewId: string; keepOldVersions: boolean; unlinkConflicts: boolean } |
    { selection: BrewSelection } | { target: CatalogOpen["target"] } | { managerPath: string; name: string; bin: string }) {
    if (this.visible()) this.dismiss()
    this.owner = owner
    this.relatedBin.set(owner.relatedBin ?? "")
    const token = ++this.sequence
    const key = this.key = this.source + ":update:" + Date.now() + ":" + token
    // Retrying must not leave the last task's error over the new terminal.
    if (this.lastResult && notice() === this.lastResult) notice.set(null)
    this.lastResult = undefined
    this.catalogAction = "target" in action ? action.target.action : undefined
    this.upgrade = "previewId" in action
    this.installingBrew.set("chinese" in action)
    this.phase.set("target" in action ? "running" : "checking")
    this.exitMessage.set("")
    this.issue.set("")
    this.logs = ""
    this.cancelRequested.set(false)
    const target: TerminalRequest = {
      namespace: owner.module, key, title: () => this.port() ? "MacPorts" : "Homebrew", channel: nativeTerminalChannel,
      open: size => {
        const session = { ...size, key, confirmed: !size.resumeOnly }
        if ("target" in action)
          return request<TerminalOpened>("terminal.catalogOpen", { module: owner.module, ...session, ...action } satisfies CatalogOpen)
        if ("chinese" in action)
          return request<TerminalOpened>(owner.module + ".brewSetup", { session, ...action } satisfies BrewSetupRequest)
        if ("bin" in action)
          return request<TerminalOpened>(owner.module + ".relatedInstall", {
            session, source: this.source, ...action,
          } satisfies RelatedInstall)
        return "previewId" in action
          ? request<TerminalOpened>(owner.module + ".brewUpgrade", { session, ...action } satisfies BrewUpgradeRequest)
          : request<TerminalOpened>(owner.module + ".brewCleanup", { session, ...action } satisfies BrewCleanupRequest)
      },
    }
    if (this.installingBrew()) {
      this.resumeSetup = () => target.open({ cols: 80, rows: 24, resumeOnly: true })
    }
    const terminal = new TerminalSession(target, {
      opened: id => {
        if (token !== this.sequence) {
          void target.channel.close(id).catch(fail)
          return
        }
        this.phase.set("running")
        if (this.installingBrew()) {
          this.setupId = id
          if (this.cancelRequested()) void this.closeSetup(true)
        } else if (this.cancelRequested()) void target.channel.write(id, "\x03").catch(fail)
      },
      focus: () => this.display?.focus(),
      reset: () => { this.logs = ""; this.display?.reset() },
      output: data => {
        this.logs = (this.logs + data).slice(-65536)
        this.display?.write(data)
      },
      drained: (id, code, canceled, error) => void this.finish(owner, token, id, code, canceled, error),
      disconnected: (error, stage) => {
        if (token !== this.sequence || (this.installingBrew() && this.phase() === "refreshing")) return
        const unknown = stage === "read" || !(error instanceof BackendError) || ["native_error", "worker"].includes(error.code)
        this.issue.set(detail(error))
        this.phase.set(unknown ? "unknown" : "failed")
        if (this.cancelRequested() && !unknown && error instanceof BackendError && error.code === "canceled")
          this.dismiss()
        else notify(this.status(), this.error(), true)
      },
    })
    this.terminal = terminal
    this.visible.set(true)
    void terminal.attach(false)
  }
  private async finish(owner: Owner, token: number, id: number, code: number, canceled: boolean, postprocess?: string) {
    if (this.sequence !== token || (this.installingBrew() && this.phase() === "refreshing")) return
    if (this.installingBrew()) {
      // Exit zero can also mean refusal. Leave output open until confirmation.
      if (code !== 0) this.exitMessage.set(t("terminalExit", { code }))
      await this.closeSetup(canceled || this.cancelRequested())
      return
    }
    this.phase.set("refreshing")
    const [catalog, installed, related, closed] = await Promise.allSettled([
      Promise.resolve().then(() => owner.catalog(code === 0 && !canceled)),
      Promise.resolve().then(owner.installed),
      Promise.resolve().then(owner.related ?? (() => true)),
      nativeTerminalChannel.close(id),
    ])
    if (this.sequence !== token) return
    const failed = [catalog, installed, related].flatMap((result, index) => {
      const name = [this.port() ? "MacPorts" : "Homebrew", t("installed"), t("brewTask.related")][index]
      if (result.status === "rejected") return [name + " · " + detail(result.reason)]
      return result.value ? [] : [name]
    })
    const messages = []
    if (code !== 0) this.exitMessage.set(t("terminalExit", { code }))
    if (postprocess) messages.push(postprocess)
    if (failed.length) messages.push(t("packageRefreshFailed", {sources: failed.join(", ")}))
    if (closed.status === "rejected") messages.push(detail(closed.reason))
    this.issue.set(messages.join("\n"))
    this.phase.set(code !== 0 || canceled ? "failed" : postprocess ? "postprocessFailed" : failed.length ? "refreshFailed" : this.upgrade ? "succeeded" : "cleaned")
    if (canceled && !failed.length && closed.status === "fulfilled") this.dismiss()
    else if (this.display && !this.issue()) {
      recordNotice(this.status(), this.error(), !!this.error())
    } else {
      notify(this.status(), this.error(), !!this.error())
      this.lastResult = notice()
    }
  }
  private async closeSetup(dismiss: boolean) {
    const token = this.sequence
    this.phase.set("refreshing")
    try {
      // A lost open reply can still leave an admitted PTY. Resume only.
      if (this.setupId === undefined) this.setupId = (await this.resumeSetup?.())?.id
      if (token !== this.sequence) return
      if (this.setupId !== undefined) await nativeTerminalChannel.close(this.setupId)
    } catch (error) {
      if (token !== this.sequence) return
      if (!(error instanceof BackendError && error.message === "terminal.session_missing")) {
        this.issue.set(detail(error))
        this.phase.set("unknown")
        return
      }
    }
    if (token !== this.sequence) return
    this.setupId = undefined
    this.resumeSetup = undefined
    this.phase.set(this.error() ? "failed" : "cleaned")
    if (dismiss) this.dismiss()
  }
  waitingForPackage() {
    return !!this.catalogAction && this.phase() === "checking"
  }
  cancel() {
    if (this.waitingForPackage() || this.cancelRequested() || !this.owner || this.finished() || !this.visible() || this.phase() === "refreshing") return
    this.cancelRequested.set(true)
    if (this.phase() === "running") {
      if (this.installingBrew()) void this.closeSetup(true)
      else this.write("\x03")
    }
    else if (!this.port() && !this.installingBrew() && !this.catalogAction) void request<boolean>(this.owner.module + ".brewCancel", {key:this.key} satisfies BrewCancel).catch(fail)
  }
  private async recheckAfterSetup() {
    const token = this.sequence
    this.phase.set("refreshing")
    try {
      await request("application.redetectEnvironment", {})
    } catch (error) {
      if (token === this.sequence) fail(error)
    }
    if (token !== this.sequence) return
    await Promise.all([...this.setupListeners].map(refresh => refresh().catch(fail)))
    if (token === this.sequence) this.phase.set("idle")
  }
  dismiss() {
    if (!this.finished()) return
    if (this.installingBrew() && this.phase() === "unknown") {
      void this.closeSetup(true)
      return
    }
    const setup = this.installingBrew()
    this.sequence++
    this.visible.set(false)
    this.terminal?.detach()
    this.terminal = undefined
    this.logs = ""
    if (setup) {
      this.setupId = undefined
      this.resumeSetup = undefined
      this.installingBrew.set(false)
    }
    if (this.phase() !== "unknown") {
      this.owner = undefined
      this.relatedBin.set("")
      this.phase.set("idle")
    }
    if (setup) void this.recheckAfterSetup()
  }
  dispose(module: string) {
    if (this.owner?.module !== module || this.installingBrew()) return
    if (!this.finished()) this.cancel()
    this.sequence++
    this.installingBrew.set(false)
    this.terminal?.detach()
    this.decline()
    this.visible.set(false)
    this.phase.set("idle")
  }
}
