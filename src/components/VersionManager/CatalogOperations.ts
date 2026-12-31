import { platform, signal } from "nsh"
import { request, type RelatedRemoval, type BrewFormulaSnapshot, type CatalogOpen, type PackageRow } from "../../bridge"
import { nativeTerminalChannel, type TerminalOpened } from "../Terminal/Provider"
import type { TerminalSessions } from "../Terminal/Sessions"
import { confirm } from "../UI"
import { packageUpdates, selection, type BrewUpdates } from "./brew/Updates"
import { PackageTaskController } from "./brew/Controller"
import { packageCommand, type Manager, type PackageSources } from "./PackageSources"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"

interface Owner {
  module: string
  label: string
  tap?: string
  tapCommand?: string
  requireTap?: boolean
  warnSeries?: boolean
  inlineBrew?: boolean
  showFormulaNames?: boolean
  portPresenceOnly?: boolean
  conflictTip?(source: string): string
  tapAttempted?(record: boolean): Promise<boolean>
  installed: () => Promise<boolean>
  brewInstalled?: () => Promise<boolean>
}

export class CatalogOperations extends PackageTaskController {
  private checked = false
  private offered?: object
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
    const { brew, port } = packageUpdates(sessions)
    this.updates = brew
    this.portUpdates = port
    this.unwatchSetup = this.updates.watchSetup(async () => {
      if (this.active && (this.visitedBrew || this.catalogs.brew.loading() || this.catalogs.brew.error() || this.catalogs.brew.data())) {
        const loaded = await this.catalogs.load("brew", true)
        if (loaded && this.active) await this.owner.installed()
      }
    })
  }
  private readonly unwatchSetup: () => void
  readonly updates: BrewUpdates
  readonly portUpdates: BrewUpdates
  private updateOwner(source: Manager, repairedFormula?: string) {
    const installed = source === "brew" && this.owner.brewInstalled ? this.owner.brewInstalled : this.owner.installed
    return { ...this.owner, installed, catalog: async (succeeded: boolean) => {
      const loaded = await this.catalogs.load(source, true)
      if (!loaded || !succeeded || !repairedFormula) return loaded
      return !!this.catalogs.brew.data()?.rows.some(item =>
        item.name === repairedFormula && item.installationKnown && !!item.version)
    } }
  }
  relatedOwner(bin: string, refresh: () => Promise<boolean>, source: Manager) {
    return { ...this.owner, warnSeries: false, relatedBin: bin, related: refresh,
      catalog: () => this.catalogs.load(source, true) }
  }
  private removing = signal<Manager | null>(null)
  async removeRelated(target: RelatedRemoval, refresh: () => Promise<void>) {
    if (!this.active || this.managerBusy(target.source)) return
    if (this.removing()) return
    this.removing.set(target.source)
    try {
      await request<boolean>(this.owner.module + ".relatedRemove", target)
      await refresh()
    } finally {
      this.removing.set(null)
    }
  }
  loadBrew() {
    this.visitedBrew = true
    if (this.updates.installingBrew()) return
    if (!this.updates.visible() || this.updates.relatedBin() || !this.updates.owns(this.owner.module))
      void this.catalogs.load("brew")
  }
  setupBrew(chinese: boolean) {
    if (!this.active || this.brewBusy() || this.catalogs.brew.error()?.code !== "managerMissing") return
    this.updates.setup(this.updateOwner("brew"), chinese)
  }
  task(source: Manager) {
    return source === "port" ? this.portUpdates : this.updates
  }
  managerBusy(source: Manager) {
    return source === "port" ? this.portBusy() : this.brewBusy()
  }
  portBusy() {
    return this.removing() === "port" || this.portUpdates.busy() || this.portUpdates.visible()
  }
  brewBusy() {
    return this.removing() === "brew" || this.updates.busy() || super.pending()
  }
  override pending() {
    return !!this.removing() || super.pending() || this.updates.owns(this.owner.module) ||
      this.portUpdates.owns(this.owner.module)
  }
  override dispose() {
    this.unwatchSetup()
    this.updates.dispose(this.owner.module)
    this.portUpdates.dispose(this.owner.module)
    super.dispose()
  }
  upgrade(row: PackageRow, snapshot: BrewFormulaSnapshot) {
    if (this.active && !this.brewBusy() && snapshot.eligible)
      void this.updates.prepare(this.updateOwner("brew"), selection(row, snapshot))
  }
  cleanup(row: PackageRow, snapshot: BrewFormulaSnapshot) {
    if (this.active && !this.brewBusy() && snapshot.kegs.length > 1 && snapshot.reason !== "identity")
      this.updates.cleanup(this.updateOwner("brew"), selection(row, snapshot))
  }
  // The first optional tap must never hold up Core results. Only ask while
  // this source is mounted. Leaving a declined offer available permits retry.
  checkTap(mounted: () => boolean) {
    const attempted = this.owner.tapAttempted
    if (!this.tap) return
    const source = this.catalogs.brew.tap ?? this.catalogs.brew
    const error = source.error()
    // A required tap precedes the formula lookup. Offer it once per
    // missing-tap response, leaving a declined offer available for retry.
    if (this.owner.requireTap && error?.code === "tapMissing") {
      if (this.active && mounted() && !this.brewBusy() && this.offered !== error) {
        this.offered = error
        void this.prepare()
      }
      return
    }
    if (!attempted || this.checked) return
    this.checked = true
    void attempted(false).then(async initiated => {
      if (initiated || !this.active) return
      if (!mounted() || this.brewBusy()) {
        this.checked = false
        return
      }
      if (source.data()?.missingTap || source.error()?.code === "tapMissing") await this.prepare()
      await attempted(true)
    }).catch(error => { if (this.active) fail(error) })
  }
  prepare() {
    if (!this.tap || this.brewBusy()) return
    const source = this.catalogs.brew.tap ?? this.catalogs.brew
    const data = source.data()
    if (source.error()?.code === "tapMissing" || data?.missingTap === this.tap)
      return this.change("brew", "tap", this.tap, "", "brew tap " + (this.owner.tapCommand ?? this.tap), data?.program?.path)
  }
  async run(source: Manager, row: PackageRow) {
    const catalog = this.catalogs[source]
    const data = catalog.data()
    const program = data?.program
    if (!this.active || !program || row.conflictingFormula || catalog.error()) return
    const trust = source === "brew" && row.trustRequired
    const command = trust ? "" : packageCommand(source, row, program)
    if (!trust && !command) return
    if (source === "brew" && platform.os !== "macos" && !this.inlineBrew && !trust) {
      return this.change(source, row.installed.length ? "uninstall" : "install", row.name, row.version, command, program.path)
    }
    if (this.managerBusy(source) || catalog.loading() ||
      !data.rows.some(item => item.name === row.name && item.version === row.version)) return
    const action = trust ? "trust" : row.installed.length ? "uninstall" : "install"
    const needsConfirmation = action === "uninstall" ||
      (action === "install" && source === "brew" && !this.inlineBrew)
    if (needsConfirmation && !(await confirm(this.owner.label, t("managerCatalog.confirm", { command })))) return
    if (!this.active || this.managerBusy(source) || catalog.loading() || catalog.error() || data !== catalog.data()) return
    this.task(source).change(this.updateOwner(source, trust ? row.name : undefined), {
      source, action, name: row.name, version: row.version, managerPath: program.path,
    })
  }
  addTap(tap: string, managerPath: string, refresh: () => Promise<boolean>) {
    if (!this.brewBusy()) return this.change("brew", "tap", tap, "", "brew tap " + tap, managerPath, refresh)
  }
  private change(
    source: Manager,
    action: Exclude<CatalogOpen["target"]["action"], "trust">,
    name: string,
    version: string,
    command: string,
    managerPath?: string,
    refresh?: () => Promise<boolean>,
  ) {
    const key = [source, action, name, version].join(":")
    return this.runTask(
      action === "tap" ? "install" : action,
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
        ...(action === "tap" ? [] : [{ name: t("installed"), run: this.owner.installed }]),
      ],
    )
  }
}
