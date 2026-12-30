import type { NoteIdentity } from "../../../core/Module/VersionPreferences"
import { platform, signal } from "nsh"
import { commands, enablePathIfFree, loadCommands, managed, togglePath } from "../../../components/ServiceManager/Commands"
import { confirm } from "../../../components/UI"
import { fail, notify } from "../../../core/Notification"
import { t } from "../../../lang"
import type { LocalVersion, LocalVersions, NodeTool, VersionProgress } from "../Wire"
import { client, Manager, message } from "./Manager"

type Row = { version: string; local?: LocalVersion }
const delay = () => new Promise<void>(resolve => setTimeout(resolve, 180))
const active = (p: VersionProgress) => ["downloading", "verifying", "installing"].includes(p.state)

export class Versions {
  readonly selected = signal<NodeTool>("default")
  readonly local = signal<LocalVersions | null>(null)
  readonly catalog = signal<string[]>([])
  readonly search = signal("")
  readonly loading = signal(false)
  readonly switching = signal("")
  readonly remoteLoading = signal(false)
  readonly remoteError = signal("")
  readonly localError = signal("")
  readonly tasks = signal<Record<string, VersionProgress>>({})
  readonly fnm
  readonly nvm
  private localRead = 0
  private entered = false
  private disposed = false
  private choosing = false
  private settings = Promise.resolve()
  private mutations = Promise.resolve()

  constructor(private installed: () => Promise<boolean>, private forget: (bin: string, row?: NoteIdentity) => Promise<void>) {
    this.fnm = new Manager("fnm", installed)
    this.nvm = new Manager("nvm", installed)
  }
  manager = () => this.selected() === "fnm" ? this.fnm : this.selected() === "nvm" ? this.nvm : undefined
  pending = () => !!Object.keys(this.tasks()).length || !!this.switching() || this.fnm.visible() || this.nvm.visible()
  dispose = () => {
    this.disposed = true
    this.fnm.dispose()
    this.nvm.dispose()
  }
  enter = () => {
    if (this.entered) return
    this.entered = true
    if (platform.os === "windows") {
      void this.readLocal()
      return
    }
    void client.specific("currentNodeTool", {}).then(tool => {
      if (!this.disposed && !this.choosing) this.selected.set(tool)
    }).catch(fail)
    void this.fnm.refresh()
    void this.nvm.refresh()
    void this.readLocal()
    void this.readCatalog()
  }
  choose = (key: string) => {
    if (key !== "default" && key !== "fnm" && key !== "nvm") return
    this.choosing = true
    this.selected.set(key)
    this.settings = this.settings.then(async () => {
      await client.specific("currentNodeTool", { tool: key })
    }).catch(fail)
  }
  private async readCatalog() {
    if (platform.os === "windows" || this.remoteLoading() || this.catalog().length) return
    this.remoteLoading.set(true)
    try {
      const rows = await client.catalog()
      if (!this.disposed) {
        this.catalog.set(rows.map(row => row.version))
        this.remoteError.set("")
      }
    } catch (error) { this.remoteError.set(message(error)) }
    finally { this.remoteLoading.set(false) }
  }
  private async readLocal() {
    const ticket = ++this.localRead
    this.loading.set(true)
    try {
      const [list] = await Promise.all([client.specific("localVersions", {}), loadCommands()])
      if (ticket !== this.localRead || this.disposed) return false
      this.local.set(list)
      this.localError.set(list.warnings.join("\n"))
      return true
    } catch (error) {
      if (ticket === this.localRead) this.localError.set(message(error))
      return false
    } finally { if (ticket === this.localRead) this.loading.set(false) }
  }
  refresh = () => {
    void this.readCatalog()
    const manager = this.manager()
    if (manager) void manager.refresh()
    else {
      commands.invalidate()
      void this.readLocal()
    }
  }
  refreshInstalled = () => {
    if (this.entered && !this.disposed) void this.readLocal()
  }
  rows = (): Row[] => {
    const manager = this.manager()
    const status = manager?.status()
    const local = this.local()
    const query = manager ? manager.search() : this.search()
    const installed = manager ? status?.versions ?? [] : local?.versions.map(v => v.version) ?? []
    const byName = new Map(local?.versions.map(row => [row.version, row]))
    const versions = new Set(installed)
    for (const v of this.catalog()) {
      if (manager || (local && (!local.arm || Number(v.split(".")[0]) > 15))) versions.add(v)
    }
    return Array.from(versions).filter(v => v.includes(query) || query.includes(v))
      .map(version => ({ version, local: manager ? undefined : byName.get(version) }))
  }
  private bound = () => platform.os === "windows"
    ? this.local()?.versions.find(row => managed(row.bin))?.bin
    : commands.state()?.managed.find(path => path.endsWith("/node"))
  // The Windows FlyEnv tab displays node.exe -v from env/node, even when
  // the generic installation table has a saved non-NTFS PATH fallback.
  current = () => platform.os === "windows" ? this.local()?.legacyCurrent : this.bound() ?? this.local()?.legacyCurrent
  switchTo = async (row: LocalVersion, automatic = false) => {
    if (this.switching() || this.disposed) return
    const bin = row.bin
    if (platform.os !== "windows" && !automatic && this.current() === bin && !managed(bin)) {
      notify("nodeVersions.external")
      return
    }
    this.switching.set(row.version)
    try {
      if (!automatic && !await this.installed()) { notify("nodeVersions.refresh", undefined, true); return }
      await loadCommands()
      if (this.disposed || commands.unavailable()) return
      if (automatic) {
        await enablePathIfFree("node", bin, () => !this.disposed && !this.bound() && !this.local()?.legacyBinding)
      } else if (platform.os === "windows") {
        const root = bin.replace(/[\\/]node\.exe$/i, "")
        if (await togglePath("node", bin, root) && !this.disposed) await this.readLocal()
      } else await togglePath("node", bin)
    } catch (error) { fail(error) }
    finally { this.switching.set("") }
  }
  private update(version: string, progress?: VersionProgress) {
    this.tasks.update(all => {
      const next = { ...all }
      if (progress) next[version] = progress
      else delete next[version]
      return next
    })
  }
  private synchronize(row: Row) {
    this.mutations = this.mutations.then(async () => {
      if (row.local) {
        const {bin, version} = row.local
        const root = platform.os === "macos" && bin.endsWith("/bin/node") ? bin.slice(0, -"/bin/node".length) : ""
        await this.forget(bin, root ? { version, installDir: root } : undefined).catch(fail)
      }
      const [local, installed] = await Promise.all([this.readLocal(), this.installed().catch(() => false)])
      if (this.disposed) return
      if (!local || !installed) { notify("nodeVersions.refresh", undefined, true); return }
      const target = this.local()?.versions.find(v => v.version === row.version)
      if (!row.local && target?.removalIdentity && !this.bound() && !this.local()?.legacyBinding)
        await this.switchTo(target, true)
    }).catch(fail)
    return this.mutations
  }
  change = async (row: Row) => {
    const { version, local } = row
    if (this.tasks()[version] || this.disposed) return
    this.update(version, { state: "idle", error: null, warning: null, percent: null })
    try {
      if (local) {
        if (managed(local.bin) || this.local()?.legacyCurrent === local.bin) { notify("nodeVersions.bound", undefined, true); return }
        if (!local.removalIdentity || !await confirm(t("uninstall"), local.bin) || this.disposed) return
        const result = await client.uninstall({ version, confirmed: true, removalIdentity: local.removalIdentity })
        if (result.warning) notify("success", result.warning, true)
        else notify("success")
      } else {
        let result: VersionProgress = await client.download({ version })
        while (!this.disposed && active(result)) {
          this.update(version, result)
          await delay()
          result = await client.specific("versionProgress", { version, cancel: false })
        }
        if (this.disposed || result.state === "cancelled") return
        if (result.state !== "installed") {
          // The shared publisher reports an occupied destination by its exact path.
          const root = this.local()?.root
          const occupied = root && result.error === root + "/v" + version
          notify(occupied ? "nodeVersions.occupied" : "nodeVersions.downloadFailed", result.error ?? undefined, true)
          return
        }
        notify("success", result.warning ?? undefined, !!result.warning)
      }
      await this.synchronize(row)
    } catch (error) { fail(error) }
    finally { this.update(version) }
  }
}
