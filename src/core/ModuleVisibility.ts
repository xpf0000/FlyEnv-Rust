import { signal } from "nsh"
import type { VisibilityItem } from "../bridge/Wire"
import type { AppModules, ModuleDefinition } from "./AppModules"

export interface VisibilityStorage {
  read(): Promise<VisibilityItem[]>
  write(modules: string[], visible: boolean): Promise<VisibilityItem[]>
}

export class ModuleVisibility {
  readonly state = signal<"loading" | "ready" | "failed">("loading")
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

  async load() {
    this.active = true
    const epoch = ++this.epoch
    this.state.set("loading")
    try {
      // A late read cannot restore the pre-write snapshot.
      await this.queue
      const items = await this.storage.read()
      if (epoch !== this.epoch || !this.active) return
      this.apply(items)
      this.error.set("")
      this.state.set("ready")
    } catch (error) {
      if (epoch !== this.epoch || !this.active) return
      this.error.set(error instanceof Error ? error.message : String(error))
      this.modules.openSettings("module")
      this.state.set("failed")
    }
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
      const saved = await this.storage.write(ids, visible)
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
