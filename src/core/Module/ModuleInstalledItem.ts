import { signal } from "nsh"
import type { InstallationIssue, Service } from "../../bridge"

export type ServiceAction = "start" | "stop" | "restart" | "check"

export interface DiscoveryProvider<Item> {
  scan(force?: boolean): Promise<Item[] | { items: Item[]; issues: InstallationIssue[]; error: Error | null }>
  fail(error: unknown): void
}

export interface InstalledProvider<Item> extends DiscoveryProvider<Item> {
  status(): Promise<Service>
  control(action: Exclude<ServiceAction, "check">, bin: string): Promise<Service>
  check?: { run(bin: string): Promise<{ output: string }>; checked(output: string): void }
}

export class InstallationsController<Item extends { bin: string }> {
  readonly installations = signal<Item[]>([])
  readonly scanError = signal("")
  readonly staleInstallations = signal<Item[]>([])
  readonly issues = signal<InstallationIssue[]>([])
  readonly selected = signal("")
  readonly fetching = signal(false)
  readonly current = () => this.installations().find((v) => v.bin === this.selected())
  private scanQueue?: Promise<boolean>
  private selectionBeforeFailure = ""

  protected generation = 0
  private freshQueue?: Promise<boolean>

  constructor(private readonly discovery: DiscoveryProvider<Item>, private readonly currentOwner = () => true) {}
  protected preferredBin(): string | null | undefined { return undefined }

  invalidate = () => {
    this.generation++
    this.selectionBeforeFailure = ""
    this.scanQueue = this.freshQueue = undefined
    this.fetching.set(false)
    this.installations.set([])
    this.issues.set([])
    this.staleInstallations.set([])
    this.scanError.set("")
    this.selected.set("")
    this.onInvalidated()
  }

  private suspendSelection() {
    if (this.selected()) this.selectionBeforeFailure = this.selected()
    this.selected.set("")
  }

  protected onInvalidated() {}

  refreshAfterChange = (): Promise<boolean> => {
    if (!this.scanQueue) return this.scan()
    if (this.freshQueue) return this.freshQueue
    const generation = this.generation
    const rescan = () => {
      if (!this.isCurrent(generation)) return false
      // A change after this scan starts must be able to queue its own follow-up.
      this.freshQueue = undefined
      return this.scan()
    }
    this.freshQueue = this.scanQueue.then(rescan, rescan)
    return this.freshQueue
  }

  protected isCurrent(generation: number) {
    return this.currentOwner() && this.generation === generation
  }

  scan = (force = true): Promise<boolean> => {
    if (this.scanQueue) return this.scanQueue
    const generation = this.generation
    this.fetching.set(true)
    this.scanQueue = this.discovery
      .scan(force)
      .then((result) => {
        if (!this.isCurrent(generation)) return false
        const report = Array.isArray(result) ? {items: result, issues: [], error: null} : result
        this.issues.set(report.issues)
        if (report.error) {
          this.staleInstallations.set(report.items.filter(v => !report.issues.some(issue => issue.bin === v.bin)))
          this.installations.set([])
          this.suspendSelection()
          this.scanError.set(report.error.message)
          this.discovery.fail(report.error)
          return false
        }
        this.staleInstallations.set([])
        this.scanError.set("")
        const items = report.items
        this.installations.set(items)
        const choice = this.selected() || this.selectionBeforeFailure
        this.selectionBeforeFailure = ""
        if (items.some(v=>v.bin===choice)) this.selected.set(choice)
        else
          this.selected.set(
            items.find((v) => v.bin === this.preferredBin())?.bin ?? items[0]?.bin ?? "",
          )
        return true
      })
      .catch((error) => {
        if (this.isCurrent(generation)) {
          if (this.installations().length) this.staleInstallations.set(this.installations())
          this.installations.set([])
          this.issues.set([])
          this.suspendSelection()
          this.scanError.set(error instanceof Error ? error.message : String(error))
          this.discovery.fail(error)
        }
        return false
      })
      .finally(() => {
        if (!this.isCurrent(generation)) return
        this.fetching.set(false)
        this.scanQueue = undefined
      })
    return this.scanQueue
  }

}

export class InstalledController<Item extends { bin: string }> extends InstallationsController<Item> {
  readonly service = signal<Service | null>(null)
  readonly serviceBusy = signal(false)
  readonly running = () => this.service()?.state === "running"
  private statusQueue?: Promise<boolean>
  private revision = 0
  private lastStatusError = ""

  constructor(private readonly provider: InstalledProvider<Item>, currentOwner = () => true) {
    super(provider, currentOwner)
  }

  protected onInvalidated() {
    this.revision++
    this.statusQueue = undefined
    this.service.set(null)
    this.serviceBusy.set(false)
    this.lastStatusError = ""
  }

  protected preferredBin() { return this.service()?.bin }
  refreshStatus = (): Promise<boolean> => {
    if (this.statusQueue) return this.statusQueue
    const revision = this.revision
    const generation = this.generation
    this.statusQueue = this.provider
      .status()
      .then((state) => {
        if (!this.isCurrent(generation) || this.revision !== revision) return false
        this.service.set(state)
        this.lastStatusError = ""
        return true
      })
      .catch((error) => {
        if (this.isCurrent(generation) && this.revision === revision && String(error) !== this.lastStatusError) {
          this.lastStatusError = String(error)
          this.provider.fail(error)
        }
        return false
      })
      .finally(() => {
        if (!this.isCurrent(generation)) return
        this.statusQueue = undefined
      })
    return this.statusQueue
  }

  serviceAction = async (action: ServiceAction, bin = this.selected()): Promise<boolean> => {
    if (this.serviceBusy() || (action !== "stop" && !this.installations().some(item => item.bin === bin))) return false
    const generation = this.generation
    const check = this.provider.check
    this.serviceBusy.set(true)
    this.revision++
    try {
      if (action === "check") {
        if (!check) return false
        const { output } = await check.run(bin)
        if (!this.isCurrent(generation)) return false
        check.checked(output.trim())
      } else {
        const state = await this.provider.control(action, bin)
        if (!this.isCurrent(generation)) return false
        this.service.set(state)
        if (state.error) this.provider.fail(new Error(state.error))
        if (state.state === "error") return false
      }
      return true
    } catch (error) {
      if (this.isCurrent(generation)) this.provider.fail(error)
      return false
    } finally {
      if (this.isCurrent(generation)) {
        this.revision++
        this.serviceBusy.set(false)
        if (this.statusQueue) void this.statusQueue.then(() => this.isCurrent(generation) && this.refreshStatus())
        else void this.refreshStatus()
      }
    }
  }

  toggleService = () => {
    void this.serviceAction(
      this.running() ? "stop" : "start",
      this.running() ? (this.service()?.bin ?? this.selected()) : this.selected(),
    )
  }
}
