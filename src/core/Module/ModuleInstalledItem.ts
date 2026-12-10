import { signal } from "nsh"
import type { Service } from "../../bridge"

export type ServiceAction = "start" | "stop" | "restart" | "check"

export interface DiscoveryProvider<Item> {
  scan(): Promise<Item[]>
  fail(error: unknown): void
}

export interface InstalledProvider<Item> extends DiscoveryProvider<Item> {
  status(): Promise<Service>
  control(action: Exclude<ServiceAction, "check">, bin: string): Promise<Service>
  check?: { run(bin: string): Promise<{ output: string }>; checked(output: string): void }
}

export class InstallationsController<Item extends { bin: string }> {
  readonly installations = signal<Item[]>([])
  readonly selected = signal("")
  readonly fetching = signal(false)
  readonly current = () => this.installations().find((v) => v.bin === this.selected())
  private scanQueue?: Promise<boolean>

  constructor(private readonly discovery: DiscoveryProvider<Item>) {}

  protected preferredBin(): string | null | undefined { return undefined }

  scan = (): Promise<boolean> => {
    if (this.scanQueue) return this.scanQueue
    this.fetching.set(true)
    this.scanQueue = this.discovery
      .scan()
      .then((items) => {
        this.installations.set(items)
        if (!items.some((v) => v.bin === this.selected()))
          this.selected.set(
            items.find((v) => v.bin === this.preferredBin())?.bin ?? items[0]?.bin ?? "",
          )
        return true
      })
      .catch((error) => {
        this.discovery.fail(error)
        return false
      })
      .finally(() => {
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
  private statusQueue?: Promise<void>
  private revision = 0
  private lastStatusError = ""

  constructor(private readonly provider: InstalledProvider<Item>) { super(provider) }

  protected preferredBin() { return this.service()?.bin }
  refreshStatus = (): Promise<void> => {
    if (this.statusQueue) return this.statusQueue
    const revision = this.revision
    this.statusQueue = this.provider
      .status()
      .then((state) => {
        if (this.revision !== revision) return
        this.service.set(state)
        this.lastStatusError = ""
      })
      .catch((error) => {
        if (this.revision === revision && String(error) !== this.lastStatusError) {
          this.lastStatusError = String(error)
          this.provider.fail(error)
        }
      })
      .finally(() => {
        this.statusQueue = undefined
      })
    return this.statusQueue
  }

  serviceAction = async (action: ServiceAction, bin = this.selected()): Promise<boolean> => {
    if (this.serviceBusy() || (!bin && action !== "stop")) return false
    const check = this.provider.check
    this.serviceBusy.set(true)
    this.revision++
    try {
      if (action === "check") {
        if (!check) return false
        check.checked((await check.run(bin)).output.trim())
      } else {
        const state = await this.provider.control(action, bin)
        this.service.set(state)
        if (state.error) this.provider.fail(new Error(state.error))
        if (state.state === "error") return false
      }
      return true
    } catch (error) {
      this.provider.fail(error)
      return false
    } finally {
      this.revision++
      this.serviceBusy.set(false)
      if (this.statusQueue) void this.statusQueue.then(this.refreshStatus)
      else void this.refreshStatus()
    }
  }

  toggleService = () => {
    void this.serviceAction(
      this.running() ? "stop" : "start",
      this.running() ? (this.service()?.bin ?? this.selected()) : this.selected(),
    )
  }
}
