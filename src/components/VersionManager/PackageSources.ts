import { platform, signal } from "nsh"
import type { CatalogProgram, PackageCatalog, PackageManagers, PackageRow } from "../../bridge"

export type Manager = "brew" | "port"
export type Source = "static" | Manager

interface Provider {
  packageManagers(): Promise<PackageManagers>
  packageCatalog(source: Manager): Promise<PackageCatalog>
}

export function platformSources(os: string, hasStatic: boolean): Source[] {
  const sources: Source[] = hasStatic ? ["static"] : []
  if (os === "macos" || os === "linux") sources.push("brew")
  if (os === "macos") sources.push("port")
  return sources
}

// A copied command may contain a private prefix with spaces or a quote.
function shellArgument(value: string) {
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
  const names = [name, ...(row.companions ?? [])].map(shellArgument).join(" ")
  if (program) {
    const executable = (program.elevated ? "/usr/bin/sudo " : "") + shellArgument(program.path)
    if (source === "brew" && platform.os === "macos") {
      const formula = name.includes("/") ? name : "homebrew/core/" + name
      return `${executable} ${action} --formula --verbose ${formula}`
    }
    if (source === "brew") return `${executable} ${action} ${name}`
    const change = action === "install" ? "install" : "uninstall --follow-dependents"
    return `${executable} clean -v ${names}\n${executable} ${change} -v ${names}`
  }
  if (source === "brew") return `brew ${action} ${name}`
  return `sudo port clean -v ${names}\nsudo port ${action === "install" ? action : "uninstall --follow-dependents"} -v ${names}`
}

export class ManagerCatalog {
  readonly data = signal<PackageCatalog | null>(null)
  readonly loading = signal(false)
  readonly error = signal<{ code: string; message: string } | null>(null)
  private request?: Promise<boolean>
  private followup?: Promise<boolean>
  private disposed = false
  constructor(private readonly read: () => Promise<PackageCatalog>) {}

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
    if (!force && (this.data() || this.error())) return Promise.resolve(!this.error())
    this.loading.set(true)
    this.request = Promise.resolve()
      .then(this.read)
      .then((result) => {
        if (this.disposed) return false
        this.data.set(result)
        this.error.set(null)
        return true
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
  dispose() {
    this.disposed = true
  }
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
  ) {
    this.options = platformSources(os, hasStatic).filter(source => source === "static" || !managers || managers.includes(source))
    if (hasStatic || this.options.length === 1) this.selected.set(this.options[0])
    this.brew = new ManagerCatalog(() => provider.packageCatalog("brew"))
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
