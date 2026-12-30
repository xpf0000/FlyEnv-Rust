import { signal } from "nsh"
import { ConfigRestarts } from "./ConfigRestarts"
import type { ConfigFile, InstallationIssue, Service } from "../../bridge"

export type ServiceAction = "start" | "stop" | "restart" | "check"

export interface DiscoveryProvider<Item> {
  scan(force?: boolean): Promise<Item[] | { items: Item[]; issues: InstallationIssue[]; error: Error | null }>
  fail(error: unknown): void
  /** Modules with an explicit version preference only select a verified matching row. */
  confirmedSelection?(): string
}

export interface InstalledProvider<Item> extends DiscoveryProvider<Item> {
  status(): Promise<Service>
  serviceErrorReported?(error: unknown, response?: Service): void
  control(action: Exclude<ServiceAction, "check">, bin: string, interactive?: boolean): Promise<Service>
  startVersion?(bin: string, interactive?: boolean): Promise<Service>
  stopVersion?(bin: string, interactive?: boolean): Promise<Service>
  retryRestart?: boolean
  restartEachSave?: boolean
  restartSaved?(bin: string, generation: number): Promise<Service>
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
        const confirmed = this.discovery.confirmedSelection?.()
        if (confirmed !== undefined) this.selected.set(items.find(v => v.bin === confirmed)?.bin ?? "")
        else if (items.some(v=>v.bin===choice)) this.selected.set(choice)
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
  // An exclusive operation cannot change kind while serviceBusy is true.
  // A configuration check locks the controls but leaves the engine running.
  private activeAction?: ServiceAction
  readonly changingService = () => this.serviceBusy() && this.activeAction !== "check"
  private readonly configFlights = signal(0)
  readonly serviceRequestPending = () => this.changingService() || this.configFlights() > 0
  readonly serviceInUse = () => this.running() || this.serviceBusy() || this.configFlights() > 0
  readonly running = () => this.service()?.state === "running"
  private readonly configRestarts?: ConfigRestarts
  private statusQueue?: Promise<boolean>
  private revision = 0
  private lastStatusError = ""

  constructor(private readonly provider: InstalledProvider<Item>, currentOwner = () => true) {
    super(provider, currentOwner)
    const restart = provider.restartSaved
    if (restart) this.configRestarts = new ConfigRestarts({
      status: this.service,
      readStatus: () => provider.status(),
      selected: () => this.current()?.bin ?? "",
      available: currentOwner,
      busy: this.serviceBusy,
      retryRestart: provider.retryRestart,
      restartEachSave: provider.restartEachSave,
      restart,
      activity: this.configActivity,
      observe: (state) => {
        this.revision++
        this.service.set(state)
      },
      fail: (error, response) => {
        this.serviceFailure(error, response)
        void this.refreshAfterService()
      },
    })
  }

  private serviceFailure(error: unknown, response?: Service) {
    this.serviceErrorReported(error, response)
    this.provider.fail(error)
  }

  // Some callers present a module-specific notice instead of provider.fail.
  serviceErrorReported(error: unknown, response?: Service) {
    this.provider.serviceErrorReported?.(error, response)
  }

  // A poll started during a request can finish after the window notice.
  // Discard it and obtain a fresh result even if polling was coalesced.
  async refreshAfterService() {
    this.revision++
    const generation = this.generation
    if (this.statusQueue) await this.statusQueue
    return this.isCurrent(generation) && this.refreshStatus()
  }

  private configActivity = (delta: number) => {
    this.configFlights.update((count) => count + delta)
    if (this.provider.restartEachSave) this.serviceBusy.set(!!this.activeAction || this.configFlights() > 0)
  }

  // A confirmed immediate restart uses the same lifecycle lock as a saved
  // document, without queuing another timer or changing the selected version.
  restartSaved = async (bin: string, generation: number) => {
    const restart = this.provider.restartSaved
    if (!restart || this.serviceBusy()) throw Error("Service is unavailable")
    this.configRestarts?.cancel()
    const current = this.generation
    this.configActivity(1)
    try {
      const state = await restart(bin, generation)
      if (this.isCurrent(current)) {
        this.revision++
        this.service.set(state)
      }
      return state
    } finally {
      this.configActivity(-1)
    }
  }

  // Reopening a config tab creates a fresh Conf instance even when the
  // document is retained to protect an unsaved draft.
  private configEditor?: object
  beginConfigEditor = () => { this.configEditor = {} }

  saveWithRestart = (write: (text: string, revision: string) => Promise<ConfigFile>) => {
    const document = {}
    return async (text: string, revision: string) => {
      const committed = this.configRestarts?.capture(this.configEditor ?? document)
      const file = await write(text, revision)
      if (file.revision !== revision) committed?.()
      return file
    }
  }

  protected onInvalidated() {
    this.configRestarts?.cancel()
    this.revision++
    this.statusQueue = undefined
    this.service.set(null)
    this.activeAction = undefined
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

  serviceAction = async (action: ServiceAction, bin = this.selected(), bound = false, interactive = true): Promise<boolean> => {
    if (this.serviceBusy() || (action !== "stop" && !this.installations().some(item => item.bin === bin))) return false
    if (action !== "check") this.configRestarts?.cancel()
    const generation = this.generation
    const check = this.provider.check
    this.activeAction = action
    this.serviceBusy.set(true)
    this.revision++
    try {
      if (action === "check") {
        if (!check) return false
        const { output } = await check.run(bin)
        if (!this.isCurrent(generation)) return false
        check.checked(output.trim())
      } else {
        const operation = bound
          ? (action === "stop" ? this.provider.stopVersion : this.provider.startVersion)
          : undefined
        if (bound && !operation) return false
        const state = operation ? await operation(bin, interactive) : await this.provider.control(action, bin, interactive)
        if (!this.isCurrent(generation)) return false
        this.service.set(state)
        if (state.error) this.serviceFailure(new Error(state.error), state)
        if (state.state === "error") return false
      }
      return true
    } catch (error) {
      if (this.isCurrent(generation)) {
        if (action === "check") this.provider.fail(error)
        else this.serviceFailure(error)
      }
      return false
    } finally {
      if (this.isCurrent(generation)) {
        this.activeAction = undefined
        this.serviceBusy.set(false)
        void this.refreshAfterService()
      }
    }
  }

  groupControl = async (action: "start" | "stop", interactive = true) => {
    const state = this.service()
    if (!state || this.serviceBusy()) return false
    if (action === "start") return this.running() || !this.selected() || this.serviceAction("start", this.selected(), false, interactive)
    return !this.running() || (!!state.bin && this.serviceAction("stop", state.bin, true, interactive))
  }

  toggleService = () => {
    void this.serviceAction(
      this.running() ? "stop" : "start",
      this.running() ? (this.service()?.bin ?? this.selected()) : this.selected(),
    )
  }
}
