import type { NoteIdentity } from "../../core/Module/VersionPreferences"
import type { JSX } from "nsh"
import type { InstallationIssue } from "../../bridge"

export interface InstalledVersion {
  bin: string
  installDir: string
  source: string
  version: string
  inPath?: boolean
  inEnvironment?: boolean
  aliases?: string[]
}

export interface ProcessStatus {
  generation?: number
  state: string
  bin: string | null
  pid: number | null
  error: string | null
}

export interface InstallationAction {
  id: string
  icon: string
  label: string
  disabled?: boolean
  run(): void
}

export interface ServiceManagerProvider<Item extends InstalledVersion = InstalledVersion> {
  name: string
  moduleId?: string
  installations(): Item[]
  issues?(): InstallationIssue[]
  issueDetails?: { neutralPath: boolean; rawError?: boolean }
  issueActions?(item: InstallationIssue): InstallationAction[]
  /** Show a clipped path independently of the delayed version error. */
  pathOverflow?: boolean
  issueVersion?(issue: InstallationIssue): string | undefined
  staleInstallations?(): Item[]
  scanError?(): string
  openInstallation?(bin: string): Promise<void>
  /** Use the standard PATH and alias entries followed by row actions, without Open. */
  commandsFirst?: boolean
  /** Show the row menu on press, by default with these actions between Open and PATH. */
  rowActions?(item: Item): InstallationAction[]
  keepColumns?: boolean
  /** Scroll all columns together even in narrow windows. */
  scrollActions?: boolean
  highlightEnvironment?: boolean | "none"
  /** Old desktop links can mark a row without granting write access. */
  inDesktopEnvironment?(item: InstalledVersion, paths: readonly string[]): boolean
  environment?: boolean
  aliases?: boolean
  selected(): string
  versionLabelOnly?: boolean
  announceSelection?: boolean
  selectVersion(bin: string): void
  fetching(): boolean
  scan(): Promise<unknown>
  service?: {
    status(): ProcessStatus | null
    rowStatus?(bin: string): ProcessStatus | null
    /** Each row controls a separate instance, with no current service badge. */
    rowControlsOnly?: boolean
    canSwitchVersion?: boolean
    busy(bin?: string): boolean
    run(action: "start" | "stop" | "restart", bin: string): Promise<unknown>
  }
  notes?: {
    get(bin: string, row?: NoteIdentity): string
    save(bin: string, text: string, row?: NoteIdentity): Promise<void>
  }
  directories?: {
    load?(): Promise<void>
    refresh(): Promise<unknown>
    choose(): Promise<string | null>
    get(): string[]
    save(paths: string[], expected?: readonly string[]): Promise<void>
  }
  componentColumns?: { label: string; value(item: Item): string }[]
  rowColumn?: {
    label: string
    width: number
    clipTrigger?: boolean
    content(item: Item): JSX.Element
    issueContent?(issue: InstallationIssue): JSX.Element | null
  }
  extraDetails?: (item: Item) => [labelKey: string, value: string][]
}
