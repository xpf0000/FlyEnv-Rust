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
  state: string
  bin: string | null
  pid: number | null
  error: string | null
}

export interface ServiceManagerProvider<Item extends InstalledVersion = InstalledVersion> {
  name: string
  moduleId?: string
  installations(): Item[]
  issues?(): InstallationIssue[]
  staleInstallations?(): Item[]
  scanError?(): string
  openInstallation?(bin: string): Promise<void>
  highlightEnvironment?: boolean
  environment?: boolean
  aliases?: boolean
  selected(): string
  versionLabelOnly?: boolean
  selectVersion(bin: string): void
  fetching(): boolean
  scan(): Promise<unknown>
  service?: {
    status(): ProcessStatus | null
    rowStatus?(bin: string): ProcessStatus | null
    canSwitchVersion?: boolean
    busy(bin?: string): boolean
    run(action: "start" | "stop" | "restart", bin: string): Promise<unknown>
  }
  notes?: {
    get(bin: string): string
    save(bin: string, text: string): Promise<void>
  }
  directories?: {
    load?(): Promise<void>
    refresh(): Promise<unknown>
    choose(): Promise<string | null>
    get(): string[]
    save(paths: string[]): Promise<void>
  }
  componentColumns?: { label: string; value(item: Item): string }[]
  extraDetails?: (item: Item) => [labelKey: string, value: string][]
}
