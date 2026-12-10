import type {
  ModuleStaticItem as StaticVersion,
  Transfer,
} from "../../core/Module/ModuleStaticItem"
import type { PackageRow } from "../../bridge"
import type { Manager, PackageSources } from "./PackageSources"
export type { StaticVersion, Transfer }
export type PackageCommand = "shell" | "version" | "install" | "uninstall"
export interface StaticSource {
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
export interface VersionManagerProvider {
  title?: string
  catalogs?: PackageSources
  operations?: { tap?: string; prepare(): void; run(source: Manager, row: PackageRow): void }
  static?: StaticSource
  brew?: { formula: string; run(action: PackageCommand): void }
  homepage?: { label: string; url: string }
}
