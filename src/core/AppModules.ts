import { signal, type JSX } from "nsh"
import { ModuleVisibility, type VisibilityStorage } from "./ModuleVisibility"
import type { StartupTarget } from "./Module/StartupTargets"
import { groups, modules } from "../navigation"

const capabilities = ["installations", "check", "service", "projectServices", "versions", "packageCatalog", "config", "logs", "terminal"] as const
export type Capability = (typeof capabilities)[number]

export interface GroupPower {
  warm():Promise<boolean>
  running():boolean
  disabled():boolean
  label(tooltip?: boolean):string
  toggle(interactive?:boolean):Promise<boolean>
}

export interface StartupGroupMenu extends GroupPower {
  groups(): { id: string; name: string; color?: string; running: boolean; disabled: boolean }[]
  toggleNamed(id: string): Promise<boolean>
}

export interface ModuleDefinition {
  typeFlag: string
  moduleType: string
  label: { en: string; zh: string }
  icon: string
  asideLabel?: { en: string; zh: string }
  sidebarColors?: boolean
  asideIcon?: { size: number; originalColors?: boolean; contain?: boolean; expandedEndPadding?: number }
  asideIndex: number
  isService: boolean
  asideSwitch?: boolean
  isTray?: boolean
  platforms?: readonly string[]
  capabilities?: readonly Capability[]
  page?: () => JSX.Element
  hideTerminalShortcut?(): boolean
  service?: { initialized?(): boolean; fetching?(): boolean; installed?(): boolean | undefined; runningVersions?(): string[]; running(): boolean; disabled(): boolean; disabledReason?(): string | undefined; toggle(): void }
  participatesInGroup?(): boolean
  prewarm?(): void
  groupControl?(action: "start" | "stop", interactive: boolean): Promise<boolean>
  startupTargets?(): Promise<StartupTarget[]>
  initialize?(): void | Promise<boolean>
  monitor?(): boolean
  inUse?(): boolean
  refreshInstalled?(): void
  refreshVersionPreferences?(): void
  tick?(): void
  dirty?(): boolean
  canLeave?(): Promise<boolean>
  selectSection?(section: string): void
  canSetVisibility?(visible: boolean): boolean | Promise<boolean>
  dispose?(): void
}

// Only unmigrated modules use the legacy catalogue. Ordering is local to a group.
export function buildNavigation(implementations: ModuleDefinition[]): ModuleDefinition[] {
  const positions = new Map<string, number>()
  const placeholders = modules.map((entry): ModuleDefinition => {
    const index = entry.asideIndex ?? positions.get(entry.group) ?? 0
    positions.set(entry.group, index + 1)
    return {
      typeFlag: entry.id,
      moduleType: entry.group,
      label: { en: entry.en, zh: entry.zh },
      icon: entry.icon,
      isService: entry.service,
      platforms: entry.platforms,
      asideIndex: index,
    }
  })
  const definitions = [...placeholders, ...implementations]
  if (new Set(definitions.map(item => item.typeFlag)).size !== definitions.length)
    throw new Error("Duplicate module registration")
  return definitions
}

function validateDefinition(item: ModuleDefinition) {
  const declared = item.capabilities ?? []
  if (new Set(declared).size !== declared.length || declared.some(cap => !capabilities.includes(cap)))
    throw new Error("Invalid capabilities for " + item.typeFlag)
  if (item.service && !item.asideSwitch && (!item.isService || (!declared.includes("service") && !declared.includes("projectServices"))))
    throw new Error("Missing service declaration for " + item.typeFlag)
}

export class AppModules {
  private readonly definitions = signal<ModuleDefinition[]>([])
  private readonly showItem = signal<Record<string, boolean>>({})
  readonly activeId = signal("")
  private readonly platform: string
  private initial = ""
  private navigationGeneration = 0
  private replacing = new Set<ModuleDefinition>()

  readonly visibility?: ModuleVisibility

  constructor(platform: string, definitions: ModuleDefinition[] = [], storage?: VisibilityStorage) {
    if (storage) this.visibility = new ModuleVisibility(this, storage)
    this.platform = platform
    if (new Set(definitions.map((item) => item.typeFlag)).size !== definitions.length)
      throw new Error("Duplicate module registration")
    definitions.forEach(validateDefinition)
    this.definitions.set(definitions.slice())
    this.reset("")
  }

  register(item: ModuleDefinition) {
    if (this.definitions().some((entry) => entry.typeFlag === item.typeFlag))
      throw new Error("Duplicate module: " + item.typeFlag)
    validateDefinition(item)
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

  navigation(): ModuleDefinition[] {
    if (this.visibility?.state() === "failed") return this.all().filter(item => item.moduleType === "settings")
    const items = this.all().filter((item) =>
      item.moduleType === "settings" || this.showItem()[item.typeFlag] !== false)
    const knownGroups = groups.map((g) => g.id)
    const custom = Array.from(new Set(items.map((item) => item.moduleType || "other")))
      .filter((id) => id !== "settings" && !knownGroups.includes(id))
    const order = ["console", "site", ...custom, ...knownGroups.slice(2), "settings"]
    return items.sort((a, b) => {
      const group = order.indexOf(a.moduleType || "other") - order.indexOf(b.moduleType || "other")
      if (group || a.moduleType === "console") return group
      const left = a.typeFlag.toLowerCase(), right = b.typeFlag.toLowerCase()
      return left < right ? -1 : left > right ? 1 : 0
    })
  }

  isVisible(id: string) {
    return this.get(id)?.moduleType === "settings" || this.showItem()[id] !== false
  }

  applyVisibility(showItem: Record<string, boolean>) {
    this.showItem.set({ ...showItem })
    if (!this.navigation().some((item) => item.typeFlag === this.activeId()))
      this.activeId.set(this.navigation()[0]?.typeFlag ?? "")
  }

  get(id: string) {
    return this.definitions().find((item) => item.typeFlag === id &&
      (!item.platforms || item.platforms.includes(this.platform)))
  }

  selected() {
    return this.get(this.activeId())
  }

  async openSettings(section: string) {
    const settings = this.all().find(item => item.moduleType === "settings")
    if (settings && await this.navigate(settings.typeFlag) && this.selected() === settings)
      settings.selectSection?.(section)
  }

  async navigate(id: string): Promise<boolean> {
    const generation = ++this.navigationGeneration
    const origin = this.selected()
    if (origin && origin.typeFlag !== id && origin.canLeave) {
      if (!await origin.canLeave() || generation !== this.navigationGeneration || this.selected() !== origin)
        return false
    }
    return this.select(id)
  }

  select(id: string): boolean {
    return this.isVisible(id) && this.openRelated(id)
  }

  // Links inside a page may open a dependency hidden from the sidebar.
  // Do not change the user's visibility preference or bypass a failed load.
  openRelated(id: string): boolean {
    const item = this.get(id)
    if (!item || this.replacing.has(item) || (item.moduleType !== "settings" && this.visibility?.state() === "failed")) return false
    this.activeId.set(id)
    return true
  }

  reset(initial: string) {
    this.initial = initial
    if (!this.select(initial)) {
      const available = this.navigation()
      this.activeId.set((available.find((item) => !!item.page) ?? available[0])?.typeFlag ?? "")
    }
  }

  // Block navigation back to the editor while the market is committing.
  // A failed mutation keeps the original object, its selection and its state.
  beginReplacement(item: ModuleDefinition) {
    if (item.dirty?.() || this.replacing.has(item)) return false
    this.replacing.add(item)
    return (committed: boolean) => {
      this.replacing.delete(item)
      if (committed) this.revoke(item)
    }
  }

  remove(id: string): boolean {
    const item = this.definitions().find((entry) => entry.typeFlag === id)
    if (!item || item.inUse?.() || item.dirty?.()) return false
    return this.revoke(item)
  }

  // The host has already drained the old service and revoked its resources.
  // An old inUse snapshot must not keep that instance in navigation.
  revoke(item: ModuleDefinition): boolean {
    if (!this.definitions().includes(item)) return false
    const id = item.typeFlag
    item.dispose?.()
    this.definitions.update((entries) => entries.filter((entry) => entry !== item))
    if (this.activeId() === id) this.activeId.set(this.navigation()[0]?.typeFlag ?? "")
    return true
  }
}
