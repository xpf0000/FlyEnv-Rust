import { signal } from "nsh"
import type { VisibilityItem, ModuleStartup, OnboardingCompletion } from "../bridge/Wire"
import type { AppModules, ModuleDefinition } from "./AppModules"

export interface VisibilityStorage {
  read(): Promise<ModuleStartup>
  complete(visibility?: VisibilityItem[]): Promise<OnboardingCompletion>
  write(modules: string[], visible: boolean, onboardingVersion: number): Promise<VisibilityItem[]>
}

export class ModuleVisibility {
  readonly state = signal<"loading" | "onboarding" | "ready" | "failed">("loading")
  readonly saving = signal(false)
  private version = 0
  private pageBeforeReadFailure?: string
  readonly error = signal("")
  readonly pending = signal<readonly string[]>([])
  private queue = Promise.resolve()
  private epoch = 0
  private active = true
  private modules: AppModules
  private storage: VisibilityStorage

  constructor(modules: AppModules, storage: VisibilityStorage) {
    this.modules = modules
    this.storage = storage
  }

  private apply(items: VisibilityItem[]) {
    this.modules.applyVisibility(Object.fromEntries(items.map(item => [item.module, item.visible])))
  }

  async load(showLoading = true) {
    this.active = true
    const epoch = ++this.epoch
    if (showLoading) this.state.set("loading")
    try {
      // A late read cannot restore the pre-write snapshot.
      await this.queue
      const startup = await this.storage.read()
      if (epoch !== this.epoch || !this.active) return
      // The recovery Settings page is only a temporary destination. Restore the interrupted
      // selection before applying the snapshot so newly hidden pages use the normal fallback.
      if (this.pageBeforeReadFailure !== undefined) {
        this.modules.select(this.pageBeforeReadFailure)
        this.pageBeforeReadFailure = undefined
      }
      this.apply(startup.visibility)
      this.version = startup.onboardingVersion
      this.error.set("")
      this.state.set(this.version >= 1 ? "ready" : "onboarding")
    } catch (error) {
      if (epoch !== this.epoch || !this.active) return
      this.error.set(error instanceof Error ? error.message : String(error))
      this.pageBeforeReadFailure ??= this.modules.activeId()
      this.modules.openSettings("module")
      this.state.set("failed")
    }
  }

  complete(visibility?: VisibilityItem[], prepare?: () => void): Promise<boolean> {
    if (!this.active || this.state() !== "onboarding" || this.saving()) return Promise.resolve(false)
    const epoch = this.epoch
    this.saving.set(true)
    const finish = this.queue.then(async () => {
      if (!this.active || epoch !== this.epoch) return false
      const result = await this.storage.complete(visibility)
      if (!this.active || epoch !== this.epoch) return false
      this.apply(result.state.visibility)
      this.version = result.state.onboardingVersion
      this.error.set("")
      try {
        if (result.committed) prepare?.()
      } finally {
        this.state.set("ready")
      }
      return true
    }).catch(error => {
      if (this.active && epoch === this.epoch)
        this.error.set(error instanceof Error ? error.message : String(error))
      return false
    }).finally(() => this.saving.set(false))
    this.queue = finish.then(() => {})
    return finish
  }

  set(items: ModuleDefinition[], visible: boolean): Promise<boolean> {
    const ids = items.map(item => item.typeFlag)
    const current = () => items.every(item => this.modules.get(item.typeFlag) === item)
    if (!this.active || this.state() !== "ready" || !ids.length || !current() ||
        items.some(item => item.moduleType === "settings" || this.pending().includes(item.typeFlag)))
      return Promise.resolve(false)
    const epoch = this.epoch
    this.pending.update(previous => [...previous, ...ids])
    const valid = () => this.active && epoch === this.epoch && current()
    const write = this.queue.then(async () => {
      for (const item of items) {
        if (!valid() || (item.canSetVisibility && !await item.canSetVisibility(visible))) return false
      }
      if (!valid()) return false
      const saved = await this.storage.write(ids, visible, this.version)
      if (!this.active || epoch !== this.epoch) return false
      this.apply(saved)
      this.error.set("")
      return true
    }).catch(error => {
      if (this.active && epoch === this.epoch)
        this.error.set(error instanceof Error ? error.message : String(error))
      return false
    }).finally(() => this.pending.update(previous => previous.filter(id => !ids.includes(id))))
    this.queue = write.then(() => {})
    return write
  }

  dispose() {
    this.active = false
    this.epoch++
  }
}
