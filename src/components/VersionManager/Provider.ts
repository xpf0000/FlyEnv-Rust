import type { BrewUpdates } from "./brew/Updates"
import type {
  ModuleStaticItem as StaticVersion,
  Transfer,
} from "../../core/Module/ModuleStaticItem"
import type { BrewFormulaSnapshot, PackageRow } from "../../bridge"
import type { Manager, PackageSources } from "./PackageSources"
export type { StaticVersion, Transfer }
export type PackageCommand = "shell" | "version" | "install" | "uninstall"
export interface StaticSource {
  /** Independent transfers can run concurrently in distinct catalog rows. */
  forRow?(item: StaticVersion): Pick<StaticSource, "active" | "busy" | "transfer" | "cancel">
  channels?: {
    items: { value: string; title: string }[]
    selected(): string
    select(value: string): void
  }
  catalog(): StaticVersion[]
  transfer(): Transfer | null
  loading(): boolean
  busy(): boolean
  active(): boolean
  error(): string
  enter(): () => void
  refresh(): Promise<unknown>
  download(item: StaticVersion): Promise<void>
  uninstall(item: StaticVersion): Promise<void>
  cancel(): Promise<void>
}
export interface ExtraSource {
  page(): import("nsh").JSX.Element
  refresh(): Promise<unknown>
  loading(): boolean
  pending(): boolean
  dispose(): void
}
export interface VersionManagerProvider {
  spacious?: boolean
  extra?: ExtraSource & { id: string; title: string; selected(): boolean; select(value: boolean): void }
  title?: string
  catalogs?: PackageSources
  operations?: {
    tap?: string
    inlineBrew?: boolean
    showFormulaNames?: boolean
    portPresenceOnly?: boolean
    conflictTip?(source: string): string
    checkTap?(mounted: () => boolean): void
    loadBrew?(): void
    setupBrew?(chinese: boolean): void
    prepare?(): void
    run?(source: Manager, row: PackageRow): void
    updates?: BrewUpdates
    portUpdates?: BrewUpdates
    brewBusy?(): boolean
    portBusy?(): boolean
    upgrade?(row: PackageRow, snapshot: BrewFormulaSnapshot): void
    cleanup?(row: PackageRow, snapshot: BrewFormulaSnapshot): void
  }
  static?: StaticSource
  insetLibrary?: boolean
  insetBrewLibrary?: boolean
  insetPortLibrary?: boolean
  inlineProgress?: boolean
  queryMessages?: { loading: string; empty: string }
  copyMessage?: string
  brew?: { formula: string; run(action: PackageCommand): void }
  homepage?: { label: string; url: string }
}
