import { signal } from "nsh"
import type { BrewUpdates } from "../../components/VersionManager/PackageSources"
import type { ExtensionCatalog, ExtensionSource, ExtensionFiles } from "./Wire"

// Loading the CLI and resolving php-config fail independently. A missing
// development tool must never replace, or delay, a valid Loaded list.
class Snapshot<T> {
  readonly value = signal<T | undefined>(undefined)
  readonly busy = signal(false)
  readonly error = signal("")
  private pending?: Promise<void>
  private again = false
  private disposed = false

  constructor(private read: () => Promise<T>, private retainOnFailure = true, private changed?: (value?: T) => void) {}

  load(force: boolean): Promise<void> {
    if (this.disposed) return Promise.resolve()
    if (this.pending) {
      if (force) this.again = true
      return this.pending
    }
    if (!force && this.value() !== undefined) return Promise.resolve()
    this.busy.set(true)
    this.error.set("")
    this.pending = Promise.resolve().then(async () => {
      try {
        while (!this.disposed) {
          try {
            const value = await this.read()
            if (!this.disposed && !this.again) {
              if (value !== this.value()) this.changed?.(value)
              this.value.set(value)
            }
          } catch (cause) {
            if (!this.disposed && !this.again) {
              if (!this.retainOnFailure) {
                this.changed?.()
                this.value.set(undefined)
              }
              this.error.set(cause instanceof Error ? cause.message : String(cause))
            }
          }
          if (!this.again) break
          this.again = false
        }
      } finally {
        this.pending = undefined
        this.busy.set(false)
      }
    })
    return this.pending
  }

  dispose() {
    this.disposed = true
  }
}

export class Extensions {
  readonly names: Snapshot<string[]>
  readonly folder: Snapshot<ExtensionFiles>
  readonly source: Snapshot<ExtensionSource>
  packages: Snapshot<ExtensionCatalog>
  private offered = false
  constructor(read: () => Promise<string[]>, folder: () => Promise<ExtensionFiles>,
    query: (list: boolean) => Promise<ExtensionCatalog>, readonly updates?: BrewUpdates) {
    const catalog = () => new Snapshot(async () => {
      const value = await query(true)
      if (value.source !== this.source.value()) throw Error("PHP package source changed")
      return value
    })
    this.packages = catalog()
    this.source = new Snapshot(async () => (await query(false)).source, false, () => {
      this.updates?.clear()
      this.packages.dispose()
      this.packages = catalog()
      this.offered = false
    })
    this.names = new Snapshot(read)
    this.folder = new Snapshot(folder, false)
  }
  open() {
    // The original rechecks the installed files when opening the drawer.
    if (!this.folder.busy()) void this.folder.load(true)
    return this.load()
  }
  load(force = false) {
    void this.folder.load(force)
    void this.source.load(force)
    return this.names.load(force)
  }
  packageBusy() {
    return this.packages.busy() || this.folder.busy()
  }
  async loadPackages(force = false) {
    const files = force || this.folder.busy() ? this.folder.load(force) : Promise.resolve()
    if (this.source.value() === "default") {
      await files
      return !this.folder.error()
    }
    const packages = this.packages
    if (force) this.updates?.clear()
    // A different installation can add the shared tap while this pane is closed.
    await Promise.all([files, packages.load(force || !!packages.value()?.missingTap)])
    const catalog = packages.value()
    if (packages !== this.packages) return false
    if (!catalog || packages.error()) {
      this.updates?.clear()
      return false
    }
    if (catalog.source === "brew" && this.updates && !catalog.missingTap) {
      const ok = await this.updates.loadNames(catalog.managerPath, catalog.rows.map(row => row.libName))
      return ok && !this.folder.error() && packages === this.packages
    }
    return catalog.source !== "port" || !this.folder.error()
  }
  rows() {
    const names = new Set(this.folder.value()?.files ?? [])
    return (this.packages.value()?.rows ?? []).map(row => ({ ...row, status: names.has(row.soname) }))
  }
  offerTap() {
    if (this.offered || this.packages.error() || !this.packages.value()?.missingTap) return false
    this.offered = true
    return true
  }
  dispose() {
    this.updates?.clear()
    this.source.dispose()
    this.packages.dispose()
    this.names.dispose()
    this.folder.dispose()
  }
}

export class ExtensionLists {
  private rows = new Map<string, Extensions>()
  constructor(private read: (bin: string) => Promise<string[]>, private directory: (bin: string) => Promise<ExtensionFiles>,
    private query: (bin: string, list: boolean) => Promise<ExtensionCatalog>,
    private metadata?: (bin: string) => BrewUpdates) {}

  row(bin: string) {
    let item = this.rows.get(bin)
    if (!item) {
      item = new Extensions(() => this.read(bin), () => this.directory(bin), list => this.query(bin, list), this.metadata?.(bin))
      this.rows.set(bin, item)
    }
    return item
  }
  dispose() {
    for (const item of this.rows.values()) item.dispose()
    this.rows.clear()
  }
}
