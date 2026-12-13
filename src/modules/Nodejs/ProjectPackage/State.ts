import { Clipboard, computed, signal } from "nsh"
import { ModuleClient } from "../../../bridge/ModuleClient"
import type { Installation } from "../../../bridge"
import { fail, notice, notify, type Notice } from "../../../core/Notification"
import { registerMessages, t } from "../../../lang"
import type { Operations, PackageChange, ProjectPackage } from "../Wire"

registerMessages("nodePackage", {
  missing: ["No package.json in this project.", "项目中没有 package.json。"],
  check: ["Check for updates", "检查更新"],
  update: ["Update package.json file", "更新package.json文件"],
  confirm: ["This action will modify the package.json file. Are you sure you want to update?",
    "此操作会改变package.json文件, 确定更新?"],
  yes: ["Yes", "确定"],
  no: ["No", "取消"],
  selectAll: ["Select all available updates", "选择全部可用更新"],
})

export const text = (key: string) => t("nodePackage." + key)
const node = new ModuleClient<Installation, Operations>("node")
const identity = (isDev: boolean, name: string) => (isDev ? "dev-" : "prod-") + name

export class PackageState {
  readonly data = signal<ProjectPackage | null>(null)
  readonly error = signal("")
  readonly checking = signal(false)
  readonly updating = signal(false)
  readonly loading = signal(false)
  readonly busy = () => this.checking() || this.updating() || this.loading()
  readonly updateDict = signal(new Map<string, PackageChange>())
  readonly selected = signal(new Set<string>())
  readonly dependencies = computed(() => {
    const file = this.data()
    if (!file) return []
    return [false, true].flatMap(isDev =>
      (isDev ? file.devDependencies : file.dependencies).map(({name, value}) => ({
        key: identity(isDev, name), name, currentVersion: value, isDev,
      })))
  })
  readonly updateDisabled = () => this.busy() || this.selected().size === 0
  // Sheet overlays cover the main window's notification layer. Mirror only
  // messages issued by this drawer and retain the shared history and timeout.
  private readonly feedback = signal<Notice | null>(null)
  readonly message = () => notice() === this.feedback() ? this.feedback() : null
  dismissMessage = () => {
    if (this.message()) notice.set(null)
    this.feedback.set(null)
  }
  report = (cause: unknown) => {
    if (!this.data()) return
    fail(cause)
    this.feedback.set(notice())
  }
  copy = async (value: string) => {
    try {
      const result = await Clipboard.writeText(value)
      if (!this.data()) return
      if (result === "failed") notify("clipboardError", undefined, true)
      else notify("copied")
      this.feedback.set(notice())
    } catch (error) { this.report(error) }
  }
  private generation = 0
  constructor(readonly id: string) {}

  private release(session: number) {
    if (session) void node.specific("releasePackage", { id: this.id, session }).catch(fail)
  }
  dispose = () => {
    this.dismissMessage()
    this.generation++
    this.release(this.data()?.session ?? 0)
    this.data.set(null)
  }
  load = async () => {
    if (this.updating() || this.loading()) return
    this.dispose()
    const generation = this.generation
    this.loading.set(true)
    this.checking.set(false)
    this.error.set("")
    this.replace([])
    try {
      const data = await node.specific("package", {id: this.id})
      if (this.generation === generation) this.data.set(data)
      else this.release(data.session)
    } catch (cause) {
      if (this.generation === generation) this.error.set(cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (this.generation === generation) this.loading.set(false)
    }
    if (this.generation === generation && this.data()?.exists) void this.doCheck()
  }
  private replace(changes: PackageChange[]) {
    this.selected.set(new Set())
    this.updateDict.set(new Map(changes.map(row => [identity(row.isDev, row.name), row])))
  }
  select = (key: string, checked: boolean) => {
    if (this.busy() || !this.updateDict().has(key)) return
    const rows = new Set(this.selected())
    if (checked) rows.add(key)
    else rows.delete(key)
    this.selected.set(rows)
  }
  selectAll = (checked: boolean) => {
    if (!this.busy()) this.selected.set(new Set(checked ? this.updateDict().keys() : []))
  }
  doCheck = async () => {
    const file = this.data(), session = file?.session
    if (!session || this.busy() || !file?.exists) return
    this.dismissMessage()
    this.checking.set(true)
    try {
      const changes = await node.specific("packageJsonUpdate", {id: this.id, session, revision: file.revision})
      if (this.data()?.session === session) this.replace(changes)
    } catch (cause) {
      if (this.data()?.session === session) this.report(cause)
    } finally {
      if (this.data()?.session === session) this.checking.set(false)
    }
  }
  doUpdate = async () => {
    const file = this.data(), session = file?.session
    if (!session || this.updateDisabled() || !file?.exists) return
    const changes = [...this.selected()].map(key => this.updateDict().get(key)!)
    this.dismissMessage()
    this.updating.set(true)
    try {
      const result = await node.specific("savePackage", {
        id: this.id, session, revision: file.revision, changes, confirmed: true,
      })
      if (this.data()?.session === session) {
        this.data.set(result.package)
        this.replace(result.remaining)
      }
    } catch (cause) {
      if (this.data()?.session === session) this.report(cause)
    } finally {
      if (this.data()?.session === session) this.updating.set(false)
    }
  }
}
