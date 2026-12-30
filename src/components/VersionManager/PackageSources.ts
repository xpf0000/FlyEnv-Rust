import { platform, signal } from "nsh"
import type {
  BrewFormulaSnapshot, BrewUpgradeCatalog, CatalogPart, CatalogProgram, PackageCatalog, PackageManagers, PackageRow,
} from "../../bridge"

export type Manager = "brew" | "port"
export type Source = "static" | Manager

interface Provider {
  packageManagers(): Promise<PackageManagers>
  packageCatalog(source: Manager, part?: CatalogPart): Promise<PackageCatalog>
  brewUpdates?(managerPath: string, names: string[]): Promise<BrewUpgradeCatalog>
}

export function platformSources(os: string, hasStatic: boolean): Source[] {
  const sources: Source[] = hasStatic ? ["static"] : []
  if (os === "macos" || os === "linux") sources.push("brew")
  if (os === "macos") sources.push("port")
  return sources
}

// A copied command may contain a private prefix with spaces or a quote.
export function shellArgument(value: string) {
  return /^[a-zA-Z0-9_@%+=:,./-]+$/.test(value) ? value : "'" + value.replaceAll("'", "'\\''") + "'"
}

export function packageCommand(source: Manager, row: PackageRow, program?: CatalogProgram) {
  const name = row.name
  if (
    !row.installationKnown ||
    !name.split("/").every((part) => /^[a-z0-9][a-z0-9@.+_-]*$/i.test(part))
  )
    return ""
  const action = row.installed.length ? "uninstall" : "install"
  const ports = [name, ...(row.companions ?? [])].map(shellArgument)
  const names = ports.join(" ")
  if (source === "port" && action === "install" && row.portInstallOption) {
    const bin = program ? (program.elevated ? "/usr/bin/sudo " : "") + shellArgument(program.path) : "sudo port"
    const option = shellArgument(row.portInstallOption)
    return [bin + " clean -v " + names, ...ports.map(port => bin + " install -v " + port + " " + option)].join("\n")
  }
  if (program) {
    const executable = (program.elevated ? "/usr/bin/sudo " : "") + shellArgument(program.path)
    if (source === "brew" && platform.os === "macos") {
      return `${executable} ${action} --formula --verbose ${fullName(name)}`
    }
    if (source === "brew") return `${executable} ${action} ${name}`
    const change = action === "install" ? "install" : "uninstall --follow-dependents"
    return `${executable} clean -v ${names}\n${executable} ${change} -v ${names}`
  }
  if (source === "brew") return `brew ${action} ${name}`
  return `sudo port clean -v ${names}\nsudo port ${action === "install" ? action : "uninstall --follow-dependents"} -v ${names}`
}

const fullName = (name: string) => name.includes("/") ? name : "homebrew/core/" + name

// Mirror the catalog's accepted name shapes. Rust still verifies membership,
// the manager and the actual receipts before preparing any mutation.
function installedFormula(row: PackageRow) {
  if (!row.installationKnown || !row.installed.length || row.name.startsWith("-")) return false
  const parts = row.name.split("/")
  const rack = parts.pop()!
  const name = rack.split("@")
  const valid = (part: string) => part !== "." && part !== ".." && /^[a-zA-Z0-9_.+-]+$/.test(part)
  return (parts.length === 0 || parts.length === 2)
    && parts.every(valid) && !rack.startsWith("-") && name.length <= 2 && name.every(valid)
}

// One instance per module. A cached base catalog may be re-entered while the
// previous metadata request is still in flight. Only the newest can publish.
export class BrewUpdates {
  private sequence = 0
  private readonly rows = signal(new Map<string, BrewFormulaSnapshot>())
  readonly error = signal("")
  readonly loading = signal(false)

  constructor(private readonly read: NonNullable<Provider["brewUpdates"]>) {}

  get(name: string) {
    return this.rows().get(fullName(name))
  }

  clear() {
    this.sequence++
    this.loading.set(false)
    this.rows.set(new Map())
    this.error.set("")
  }

  async load(data: PackageCatalog) {
    const names = [...new Set(data.rows.filter(installedFormula).map(row => row.name))]
    return this.loadNames(data.program?.path, names)
  }

  async loadNames(path: string | undefined, names: string[]) {
    this.clear()
    const sequence = this.sequence
    if (!path || !names.length) return true
    this.loading.set(true)
    try {
      const result = await this.read(path, names)
      // An older caller still gets its own result, without publishing it.
      if (sequence !== this.sequence) return !result.failures.length
      const requested = new Set(names.map(fullName))
      const rows = new Map<string, BrewFormulaSnapshot>()
      for (const row of result.rows) {
        if (requested.has(row.formula)) rows.set(row.formula, row)
      }
      for (const failure of result.failures) rows.delete(fullName(failure.formula))
      this.rows.set(rows)
      this.error.set(result.failures.map(item => item.formula + ": " + item.error).join("\n"))
      return result.failures.length === 0
    } catch (error) {
      if (sequence === this.sequence)
        this.error.set(error instanceof Error ? error.message : String(error))
      return false
    } finally {
      if (sequence === this.sequence) this.loading.set(false)
    }
  }
}

export class ManagerCatalog {
  readonly data = signal<PackageCatalog | null>(null)
  readonly loading = signal(false)
  readonly fetching = () => this.loading() || !!this.updates?.loading()
  readonly error = signal<{ code: string; message: string } | null>(null)
  private request?: Promise<boolean>
  private followup?: Promise<boolean>
  private disposed = false
  constructor(private readonly read: () => Promise<PackageCatalog>, readonly updates?: BrewUpdates,
    readonly tap?: ManagerCatalog) {}

  load(force = false): Promise<boolean> {
    if (this.disposed) return Promise.resolve(false)
    if (this.request) {
      if (!force) return this.request
      if (!this.followup)
        this.followup = this.request.then(() => {
          this.followup = undefined
          return this.load(true)
        })
      return this.followup
    }
    // A missing or slow optional tap cannot delay the formula list, and the
    // prompt can appear while brew info is still pending.
    if (this.tap) void this.tap.load(force)
    if (!force && this.error()) return Promise.resolve(false)
    const cached = this.data()
    if (!force && cached) return this.loadUpdates(cached)
    this.updates?.clear()
    this.loading.set(true)
    this.request = Promise.resolve()
      .then(this.read)
      .then((result) => {
        if (this.disposed) return false
        this.data.set(result)
        this.error.set(null)
        if (!this.updates) return true
        // The base catalog can be used immediately. The caller awaiting a
        // post-operation refresh also needs to know if metadata failed.
        this.loading.set(false)
        return this.loadUpdates(result)
      })
      .catch((cause: unknown) => {
        if (!this.disposed)
          this.error.set({
            code: (cause as { code?: string })?.code || "managerFailed",
            message: cause instanceof Error ? cause.message : String(cause),
          })
        return false
      })
      .finally(() => {
        this.request = undefined
        if (!this.disposed) this.loading.set(false)
      })
    return this.request
  }
  private async loadUpdates(data: PackageCatalog) {
    return this.updates ? await this.updates.load(data) && !this.disposed : true
  }
  dispose() {
    this.disposed = true
    this.tap?.dispose()
    this.updates?.clear()
  }
}

// Original brew/setup.ts ranks the available release, including the number
// of components. Equal keys retain the catalog order.
function releaseKey(version: string) {
  return parseInt(version.split(".").map((part, index) => {
    if (!index) return part
    const value = parseInt(part)
    return Number.isNaN(value) ? "00" : value < 10 ? "0" + value : String(value)
  }).join(""))
}

/** A module owns the source selection and each manager's last successful read. */
export class PackageSources {
  readonly options: Source[]
  readonly selected = signal<Source | null>(null)
  readonly discoveryError = signal("")
  readonly brew: ManagerCatalog
  readonly port: ManagerCatalog
  private detection?: Promise<void>
  private disposed = false

  constructor(
    os: string,
    hasStatic: boolean,
    private readonly provider: Provider,
    managers?: readonly Manager[],
    brewOrder: "catalog" | "availableVersion" = "catalog",
    independentTap = false,
  ) {
    this.options = platformSources(os, hasStatic).filter(source => source === "static" || !managers || managers.includes(source))
    if (hasStatic || this.options.length === 1) this.selected.set(this.options[0])
    const updates = os === "macos" && provider.brewUpdates
      ? new BrewUpdates((path, names) => provider.brewUpdates!(path, names))
      : undefined
    const tap = independentTap ? new ManagerCatalog(() => provider.packageCatalog("brew", "tap")) : undefined
    this.brew = new ManagerCatalog(async () => {
      const catalog = await provider.packageCatalog("brew", tap ? "formulae" : undefined)
      if (brewOrder === "catalog") return catalog
      return { ...catalog, rows: [...catalog.rows].sort((a, b) => releaseKey(b.version) - releaseKey(a.version)) }
    }, updates, tap)
    this.port = new ManagerCatalog(() => provider.packageCatalog("port"))
  }
  async load(source: Manager, force = false) {
    const loaded = await this[source].load(force)
    if (loaded && !this.disposed) this.discoveryError.set("")
    return loaded
  }
  choose(source: Source) {
    if (!this.disposed && this.options.includes(source)) this.selected.set(source)
  }
  detectDefault() {
    if (this.selected() || this.detection || !this.options.length || this.disposed) return
    this.detection = this.provider
      .packageManagers()
      .then((found) => {
        if (!this.selected()) this.choose(!found.brew && found.port ? "port" : "brew")
      })
      .catch((cause: unknown) => {
        if (!this.disposed && !this.selected()) {
          this.discoveryError.set(cause instanceof Error ? cause.message : String(cause))
          this.choose("brew")
        }
      })
  }
  dispose() {
    this.disposed = true
    this.brew.dispose()
    this.port.dispose()
  }
}
