import { signal } from "nsh"
import type { Service } from "../../bridge"

export type ServiceAction = "start" | "stop" | "restart" | "check"

export interface InstalledProvider<Item extends { bin: string }> {
  scan(): Promise<Item[]>
  status(): Promise<Service>
  control(action: Exclude<ServiceAction, "check">, bin: string): Promise<Service>
  check(bin: string): Promise<{ output: string }>
  checked(output: string): void
  fail(error: unknown): void
}

export class InstalledController<Item extends { bin: string }> {
  readonly installations = signal<Item[]>([])
  readonly selected = signal("")
  readonly service = signal<Service | null>(null)
  readonly serviceBusy = signal(false)
  readonly fetching = signal(false)
  readonly current = () => this.installations().find((v) => v.bin === this.selected())
  readonly running = () => this.service()?.state === "running"
  private statusQueue?: Promise<void>
  private scanQueue?: Promise<boolean>
  private revision = 0
  private lastStatusError = ""

  constructor(private readonly provider: InstalledProvider<Item>) {}

  scan = (): Promise<boolean> => {
    if (this.scanQueue) return this.scanQueue
    this.fetching.set(true)
    this.scanQueue = this.provider
      .scan()
      .then((items) => {
        this.installations.set(items)
        if (!items.some((v) => v.bin === this.selected()))
          this.selected.set(
            items.find((v) => v.bin === this.service()?.bin)?.bin ?? items[0]?.bin ?? "",
          )
        return true
      })
      .catch((error) => {
        this.provider.fail(error)
        return false
      })
      .finally(() => {
        this.fetching.set(false)
        this.scanQueue = undefined
      })
    return this.scanQueue
  }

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
    this.serviceBusy.set(true)
    this.revision++
    try {
      if (action === "check") {
        this.provider.checked((await this.provider.check(bin)).output.trim())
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
