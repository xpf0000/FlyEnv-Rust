export type PackageCommand = "shell" | "version" | "install" | "uninstall"
export interface StaticVersion {
  version: string
  url: string
  installed: boolean
}
export interface Transfer {
  state: string
  version: string
  bytes: number
  total: number | null
  speed: number
  percent: number | null
  error: string | null
}
export interface StaticSource {
  catalog(): StaticVersion[]
  transfer(): Transfer | null
  loading(): boolean
  busy(): boolean
  active(): boolean
  error(): string
  enter(): () => void
  refresh(): Promise<void>
  download(item: StaticVersion): Promise<void>
  uninstall(item: StaticVersion): Promise<void>
  cancel(): Promise<void>
}
export interface VersionManagerProvider {
  static?: StaticSource
  brew?: { formula: string; run(action: PackageCommand): void }
  homepage?: { label: string; url: string }
}
