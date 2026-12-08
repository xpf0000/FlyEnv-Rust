import { signal, type JSX } from "nsh"
import { groups, modules } from "../navigation"

export type Capability = "service" | "versions" | "config" | "logs" | "terminal"

export interface ModuleDefinition {
  typeFlag: string
  moduleType: string
  label: { en: string; zh: string }
  icon: string
  asideIndex: number
  isService: boolean
  isTray?: boolean
  platforms?: readonly string[]
  capabilities?: readonly Capability[]
  page?: () => JSX.Element
  service?: { running(): boolean; disabled(): boolean; toggle(): void }
  initialize?(): void
  refreshInstalled?(): void
  tick?(): void
  dirty?(): boolean
  stopForExit?(): Promise<boolean>
  dispose?(): void
}

// The existing navigation catalogue owns built-in order, labels and platform
// visibility. Installed features supply their page, capabilities and lifecycle.
export function buildNavigation(implementations: ModuleDefinition[]): ModuleDefinition[] {
  const features = new Map<string, ModuleDefinition>()
  for (const item of implementations) {
    if (features.has(item.typeFlag)) throw new Error("Duplicate module: " + item.typeFlag)
    features.set(item.typeFlag, item)
  }
  const builtins: ModuleDefinition[] = modules.map((entry, asideIndex) => {
    const feature = features.get(entry.id)
    features.delete(entry.id)
    return {
      ...feature,
      typeFlag: entry.id,
      moduleType: entry.group,
      label: { en: entry.en, zh: entry.zh },
      icon: entry.icon,
      isService: entry.service,
      platforms: entry.platforms,
      asideIndex,
    }
  })
  return [...builtins, ...features.values()]
}

export class AppModules {
  private readonly definitions = signal<ModuleDefinition[]>([])
  readonly activeId = signal("")
  private readonly platform: string
  private initial = ""

  constructor(platform: string, definitions: ModuleDefinition[] = []) {
    this.platform = platform
    if (new Set(definitions.map((item) => item.typeFlag)).size !== definitions.length)
      throw new Error("Duplicate module registration")
    this.definitions.set(definitions.slice())
    this.reset("")
  }

  register(item: ModuleDefinition) {
    if (this.definitions().some((entry) => entry.typeFlag === item.typeFlag))
      throw new Error("Duplicate module: " + item.typeFlag)
    this.definitions.update((entries) => [...entries, item])
    if (!this.activeId()) this.reset(this.initial)
  }

  all(): ModuleDefinition[] {
    const order = (group: string) => {
      const index = groups.findIndex((entry) => entry.id === group)
      return index < 0 ? groups.length : index
    }
    return this.definitions()
      .filter((item) => !item.platforms || item.platforms.includes(this.platform))
      .sort((a, b) => order(a.moduleType) - order(b.moduleType) || a.asideIndex - b.asideIndex)
  }

  get(id: string) {
    return this.definitions().find((item) => item.typeFlag === id &&
      (!item.platforms || item.platforms.includes(this.platform)))
  }

  selected() {
    return this.get(this.activeId())
  }

  select(id: string): boolean {
    if (!this.get(id)) return false
    this.activeId.set(id)
    return true
  }

  reset(initial: string) {
    this.initial = initial
    if (!this.select(initial)) {
      const available = this.all()
      this.activeId.set((available.find((item) => !!item.page) ?? available[0])?.typeFlag ?? "")
    }
  }

  remove(id: string): boolean {
    const item = this.definitions().find((entry) => entry.typeFlag === id)
    if (!item) return false
    item.dispose?.()
    this.definitions.update((entries) => entries.filter((entry) => entry !== item))
    if (this.activeId() === id) this.reset(this.initial)
    return true
  }
}
