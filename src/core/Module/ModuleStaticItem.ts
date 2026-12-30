import { signal } from "nsh"

import type { Version, VersionRemoval, Download } from "../../bridge"
export type Transfer = Download & { url?: string; occurrence?: number }
export interface ModuleStaticItem extends Omit<Version, "managed"> {
  managed?: boolean
  name?: string
  displayVersion?: string
  disabled?: boolean
  fetchCommand?: string
  occurrence?: number
}

export interface StaticOperations {
  refreshOnEnter?: boolean
  /** Static setup reloads the catalog and scans local versions even when
   * the installer resolves false. No refresh for an explicit cancellation. */
  refreshOnTransferEnd?: boolean
  catalog(): Promise<ModuleStaticItem[]>
  watch(update: (next: Transfer) => void): () => void
  download(request: Readonly<{ version: string }>): Promise<Transfer>
  cancel(): Promise<Transfer>
  uninstall(request: Readonly<VersionRemoval & { confirmed: true }>): Promise<unknown>
  confirmUninstall(version: string, identity?: string): Promise<boolean | string>
  refreshInstalled(): Promise<boolean>
  installedWarning?(message: string): void
  partial(version: string): void
  fail(error: unknown): void
}

const inProgress = (state?: string) =>
  state === "downloading" || state === "verifying" || state === "installing"

export class StaticController {
  readonly catalog = signal<ModuleStaticItem[]>([])
  readonly transfer = signal<Transfer | null>(null)
  readonly loading = signal(false)
  readonly busy = signal(false)
  readonly error = signal("")
  readonly active = () => inProgress(this.transfer()?.state)
  private loaded = false
  private catalogRequest?: Promise<boolean>
  private views = 0
  private starting = false
  private downloadTarget?: Pick<ModuleStaticItem, "version" | "url" | "occurrence">
  private stopWatching?: () => void
  private generation = 0
  private event = 0
  private disposed = false

  constructor(private readonly provider: StaticOperations) {}

  refresh(load?: StaticOperations["catalog"]): Promise<boolean> {
    if (this.disposed) return Promise.resolve(false)
    if (this.catalogRequest) return this.catalogRequest
    this.loading.set(true)
    this.error.set("")
    this.catalogRequest = Promise.resolve()
      .then(() => load ? load() : this.provider.catalog())
      .then((items) => {
        if (this.disposed) return false
        const occurrences = new Map<string, number>()
        this.catalog.set(items.map(item => {
          const key = JSON.stringify([item.version, item.url])
          const occurrence = occurrences.get(key) ?? 0
          occurrences.set(key, occurrence + 1)
          return occurrence ? { ...item, occurrence } : item
        }))
        this.loaded = items.length > 0
        return true
      })
      .catch((error) => {
        if (!this.disposed) this.error.set(error instanceof Error ? error.message : String(error))
        return false
      })
      .finally(() => {
        this.loading.set(false)
        this.catalogRequest = undefined
      })
    return this.catalogRequest
  }

  enter(): () => void {
    if (this.disposed) return () => {}
    this.views++
    if (!this.loaded || this.provider.refreshOnEnter) void this.refresh()
    if (!this.starting) this.watch()
    let left = false
    return () => {
      if (left) return
      left = true
      this.views--
      this.releaseIfIdle()
    }
  }
  private watch() {
    if (this.stopWatching) return
    const generation = ++this.generation
    const stop = this.provider.watch((next) => {
      if (this.disposed || this.generation !== generation) return
      this.event++
      this.update(next)
      if (!this.active()) this.release()
    })
    if (this.generation === generation) this.stopWatching = stop
    else stop()
  }
  private update(next: Transfer) {
    const previous = this.transfer()
    const target = this.downloadTarget
    const finishing = this.starting || (previous?.version === next.version && inProgress(previous.state))
    this.transfer.set(target?.version === next.version ? { ...next, url: target.url, occurrence: target.occurrence } : next)
    if (
      next.state === "installed" &&
      (previous?.state !== "installed" || previous.version !== next.version)
    ) {
      if (next.warning) this.provider.installedWarning?.(next.warning)
      void this.refreshAfterChange(next.version, finishing ? true : undefined)
    }
    if (
      next.state === "error" &&
      (previous?.state !== "error" || previous.version !== next.version)
    ) {
      if (next.error) this.provider.fail(next.error)
      if (finishing && this.provider.refreshOnTransferEnd) void this.refreshAfterChange(next.version)
    }
  }
  private async refreshAfterChange(version: string, published?: boolean) {
    // A catalog read initiated before installation may still describe the old package tree.
    const olderCatalog = this.catalogRequest
    const refreshCatalog = async () => {
      if (olderCatalog) await olderCatalog
      // A successful local publish/removal remains visible if the subsequent catalog read fails.
      // An initial snapshot from an earlier session must be checked against disk first.
      if (!this.disposed && published !== undefined) {
        this.catalog.update((rows) =>
          rows.map((row) =>
            row.version === version ? { ...row, installed: published, managed: published } : row,
          ),
        )
      }
      return this.refresh()
    }
    // refresh() schedules its catalog request in a microtask. Start the scan
    // after that request without making it depend on the catalog response.
    const results = await Promise.allSettled(this.provider.refreshOnTransferEnd && published !== false
      ? [refreshCatalog(), Promise.resolve().then(() => this.provider.refreshInstalled())]
      : [this.provider.refreshInstalled(), refreshCatalog()])
    if (!this.disposed && results.some((result) => result.status === "rejected" || !result.value))
      this.provider.partial(version)
  }
  private releaseIfIdle() {
    if (!this.views && !this.busy() && !this.active()) this.release()
  }
  private release() {
    this.generation++
    const stop = this.stopWatching
    this.stopWatching = undefined
    stop?.()
  }
  private async change(work: () => Promise<void>) {
    if (this.disposed || this.busy()) return
    this.busy.set(true)
    try {
      await work()
    } catch (error) {
      if (!this.disposed) this.provider.fail(error)
    } finally {
      this.busy.set(false)
      this.releaseIfIdle()
    }
  }
  async download(item: ModuleStaticItem) {
    if (this.active() || item.disabled || item.managed || item.installed) return
    const request = Object.freeze({ version: item.version })
    await this.change(async () => {
      this.downloadTarget = { version: request.version, url: item.url, occurrence: item.occurrence }
      this.starting = true
      this.release()
      try {
        const response = await this.provider.download(request)
        if (!this.disposed) this.update(response)
      } finally {
        this.starting = false
        if (!this.disposed && (this.active() || this.views)) this.watch()
      }
    })
  }
  async cancel() {
    if (!this.active()) return
    await this.change(async () => {
      const started = this.event
      const response = await this.provider.cancel()
      if (!this.disposed && this.event === started) {
        this.update(response)
        if (!this.active()) this.release()
      }
    })
  }
  async uninstall(item: ModuleStaticItem) {
    if (this.active() || item.disabled || !(item.managed ?? item.installed)) return
    const { version, removalIdentity } = item
    await this.change(async () => {
      const choice = await this.provider.confirmUninstall(version, removalIdentity)
      if (!choice || this.disposed) return
      const request = Object.freeze({
        version, confirmed: true as const,
        ...(removalIdentity ? { removalIdentity } : {}),
        ...(typeof choice === "string" ? { confirmation: choice } : {}),
      })
      await this.provider.uninstall(request)
      if (!this.disposed) await this.refreshAfterChange(request.version, false)
    })
  }
  dispose() {
    this.disposed = true
    this.release()
  }
}
