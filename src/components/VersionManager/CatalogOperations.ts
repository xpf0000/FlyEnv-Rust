import { signal } from "nsh"
import { request, type RelatedRemoval, type BrewFormulaSnapshot, type CatalogOpen, type PackageRow } from "../../bridge"
import { nativeTerminalChannel, type TerminalOpened } from "../Terminal/Provider"
import type { TerminalSessions } from "../Terminal/Sessions"
import { confirm } from "../UI"
import { brewUpdates, selection, type BrewUpdates } from "./brew/Updates"
import { PackageTaskController } from "./brew/Controller"
import { packageCommand, trustCommand, type Manager, type PackageSources } from "./PackageSources"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"

interface Owner {
  module: string
  label: string
  tap?: string
  warnSeries?: boolean
  inlineBrew?: boolean
  showFormulaNames?: boolean
  portPresenceOnly?: boolean
  conflictTip?(source: string): string
  tapAttempted?(record: boolean): Promise<boolean>
  installed: () => Promise<boolean>
}

export class CatalogOperations extends PackageTaskController {
  private checked = false
  private visitedBrew = false
  get inlineBrew() { return this.owner.inlineBrew }
  get showFormulaNames() { return this.owner.showFormulaNames }
  get portPresenceOnly() { return this.owner.portPresenceOnly }
  get conflictTip() { return this.owner.conflictTip }
  get tap() {
    return this.owner.tap
  }

  constructor(
    sessions: TerminalSessions,
    private readonly catalogs: PackageSources,
    private readonly owner: Owner,
  ) {
    super({
      sessions,
      confirm: (command) => confirm(owner.label, t("managerCatalog.confirm", { command })),
      busy: () => notify("busy"),
      complete: (result) => {
        if (result.outcome === "openFailed") return notify("operationFailed", result.error, true)
        const detail = result.refreshErrors.length
          ? t("packageRefreshFailed", { sources: result.refreshErrors.join(", ") })
          : undefined
        notify(result.outcome === "canceled" ? "terminalCanceled" : "managerCatalog.exited", detail, result.outcome !== "succeeded", { code: result.code })
      },
    })
    this.updates = brewUpdates(sessions)
    this.unwatchSetup = this.updates.watchSetup(async () => {
      if (this.active && (this.visitedBrew || this.catalogs.brew.loading() || this.catalogs.brew.error() || this.catalogs.brew.data())) {
        const loaded = await this.catalogs.load("brew", true)
        if (loaded && this.active) await this.owner.installed()
      }
    })
  }
  private readonly unwatchSetup: () => void
  readonly updates: BrewUpdates
  private updateOwner() {
    return { ...this.owner, catalog: () => this.catalogs.load("brew", true) }
  }
  relatedOwner(bin: string, refresh: () => Promise<boolean>, source: Manager) {
    return { ...this.owner, warnSeries: false, relatedBin: bin, related: refresh, source,
      catalog: () => this.catalogs.load(source, true) }
  }
  private removing = signal(false)
  async removeRelated(target: RelatedRemoval, refresh: () => Promise<void>) {
    if (!this.active || this.brewBusy()) return
    this.removing.set(true)
    try {
      await request<boolean>(this.owner.module + ".relatedRemove", target)
      await refresh()
    } finally {
      this.removing.set(false)
    }
  }
  loadBrew() {
    this.visitedBrew = true
    if (!this.updates.installingBrew() && !this.ownBrewTerminal()) void this.catalogs.load("brew")
  }
  setupBrew(chinese: boolean) {
    if (!this.active || this.brewBusy() || this.catalogs.brew.error()?.code !== "managerMissing") return
    this.updates.setup(this.updateOwner(), chinese)
  }
  ownBrewTerminal() {
    return !this.updates.relatedBin() && this.updates.visible() && this.updates.owns(this.owner.module)
  }
  brewBusy() {
    return this.removing() || this.updates.busy() || super.pending()
  }
  override pending() {
    return this.removing() || super.pending() || this.updates.owns(this.owner.module)
  }
  override dispose() {
    this.unwatchSetup()
    this.updates.dispose(this.owner.module)
    super.dispose()
  }
  upgrade(row: PackageRow, snapshot: BrewFormulaSnapshot) {
    if (this.active && !this.brewBusy() && snapshot.eligible)
      void this.updates.prepare(this.updateOwner(), selection(row, snapshot))
  }
  cleanup(row: PackageRow, snapshot: BrewFormulaSnapshot) {
    if (this.active && !this.brewBusy() && snapshot.kegs.length > 1 && snapshot.reason !== "identity")
      this.updates.cleanup(this.updateOwner(), selection(row, snapshot))
  }
  // The first optional tap must never hold up Core results. Only ask while
  // this source is mounted. Leaving a declined offer available permits retry.
  checkTap(mounted: () => boolean) {
    const attempted = this.owner.tapAttempted
    if (!attempted || this.checked || !this.tap) return
    this.checked = true
    void attempted(false).then(async initiated => {
      if (initiated || !this.active) return
      if (!mounted() || this.brewBusy()) {
        this.checked = false
        return
      }
      if (this.catalogs.brew.data()?.missingTap) await this.prepare()
      await attempted(true)
    }).catch(error => { if (this.active) fail(error) })
  }
  prepare() {
    if (!this.tap || this.brewBusy()) return
    const data = this.catalogs.brew.data()
    if (this.catalogs.brew.error()?.code === "tapMissing" || data?.missingTap === this.tap)
      return this.change("brew", "tap", this.tap, "", "brew tap " + this.tap, data?.program?.path)
  }
  repair(row: PackageRow) {
    const brew = this.catalogs.brew
    const data = brew.data()
    if (!this.active || this.brewBusy() || brew.loading() || brew.error() || !data?.rows.includes(row)) return
    const command = trustCommand(row, this.tap, data.program)
    if (!command || !data.program) return
    return this.change("brew", "trust", row.name, "", command, data.program.path, async () => {
      const loaded = await this.catalogs.load("brew", true)
      return loaded && !!brew.data()?.rows.some(item =>
        item.name === row.name && item.installationKnown && !!item.version)
    })
  }
  async run(source: Manager, row: PackageRow) {
    const program = this.catalogs[source].data()?.program
    const command = packageCommand(source, row, program)
    if (!this.active || !program || !command || row.conflictingFormula || this.catalogs[source].error()) return
    if (source === "brew" && this.inlineBrew) {
      if (this.brewBusy()) return
      const action = row.installed.length ? "uninstall" : "install"
      if (action === "uninstall" && !(await confirm(this.owner.label, t("managerCatalog.confirm", { command })))) return
      if (this.active && !this.brewBusy()) this.updates.change(this.updateOwner(), {
        source, action, name: row.name, version: row.version, managerPath: program.path,
      })
      return
    }
    return this.change(
      source,
      row.installed.length ? "uninstall" : "install",
      row.name,
      row.version,
      command,
      program.path,
    )
  }
  addTap(tap: string, managerPath: string, refresh: () => Promise<boolean>) {
    if (!this.brewBusy()) return this.change("brew", "tap", tap, "", "brew tap " + tap, managerPath, refresh)
  }
  private change(
    source: Manager,
    action: CatalogOpen["target"]["action"],
    name: string,
    version: string,
    command: string,
    managerPath?: string,
    refresh?: () => Promise<boolean>,
  ) {
    const key = [source, action, name, version].join(":")
    return this.runTask(
      action === "tap" || action === "trust" ? "install" : action,
      {
        namespace: this.owner.module,
        key,
        title: () => command,
        channel: nativeTerminalChannel,
        open: (size) =>
          request<TerminalOpened>("terminal.catalogOpen", {
            module: this.owner.module,
            key,
            target: { source, action, name, version, managerPath },
            confirmed: !size.resumeOnly,
            ...size,
          } satisfies CatalogOpen),
      },
      [
        {
          name: source === "brew" ? "Homebrew" : "MacPorts",
          run: refresh ?? (() => this.catalogs.load(source, true)),
        },
        ...(action === "tap" || action === "trust" ? [] : [{ name: t("installed"), run: this.owner.installed }]),
      ],
    )
  }
}
