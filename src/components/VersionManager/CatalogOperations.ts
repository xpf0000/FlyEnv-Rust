import { request, type BrewFormulaSnapshot, type CatalogOpen, type PackageRow } from "../../bridge"
import { nativeTerminalChannel, type TerminalOpened } from "../Terminal/Provider"
import type { TerminalSessions } from "../Terminal/Sessions"
import { confirm } from "../UI"
import { brewUpdates, selection, type BrewUpdates } from "./brew/Updates"
import { PackageTaskController } from "./brew/Controller"
import { packageCommand, type Manager, type PackageSources } from "./PackageSources"
import { notify } from "../../core/Notification"
import { t } from "../../lang"

interface Owner {
  module: string
  label: string
  tap?: string
  warnSeries?: boolean
  installed: () => Promise<boolean>
}

export class CatalogOperations extends PackageTaskController {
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
  }
  readonly updates: BrewUpdates
  private updateOwner() {
    return { ...this.owner, catalog: () => this.catalogs.load("brew", true) }
  }
  ownBrewTerminal() {
    return this.updates.visible() && this.updates.owns(this.owner.module)
  }
  brewBusy() {
    return this.updates.busy() || super.pending()
  }
  override pending() {
    return super.pending() || this.updates.owns(this.owner.module)
  }
  override dispose() {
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
  prepare() {
    if (this.tap && this.catalogs.brew.error()?.code === "tapMissing")
      this.change("brew", "tap", this.tap, "", "brew tap " + this.tap)
  }
  run(source: Manager, row: PackageRow) {
    const program = this.catalogs[source].data()?.program
    const command = packageCommand(source, row, program)
    if (program && command && !this.catalogs[source].error())
      this.change(
        source,
        row.installed.length ? "uninstall" : "install",
        row.name,
        row.version,
        command,
        program.path,
      )
  }
  private change(
    source: Manager,
    action: "tap" | "install" | "uninstall",
    name: string,
    version: string,
    command: string,
    managerPath?: string,
  ) {
    const key = [source, action, name, version].join(":")
    void this.runTask(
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
          run: () => this.catalogs.load(source, true),
        },
        ...(action === "tap" ? [] : [{ name: t("installed"), run: this.owner.installed }]),
      ],
    )
  }
}
