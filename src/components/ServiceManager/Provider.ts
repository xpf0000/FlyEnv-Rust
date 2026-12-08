export interface InstalledVersion {
  bin: string
  installDir: string
  source: string
  version: string
  inPath?: boolean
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
  installations(): Item[]
  selected(): string
  selectVersion(bin: string): void
  fetching(): boolean
  scan(): Promise<unknown>
  service?: {
    status(): ProcessStatus | null
    busy(): boolean
    run(action: "start" | "stop" | "restart", bin: string): Promise<unknown>
  }
  notes?: {
    get(bin: string): string
    save(bin: string, text: string): Promise<void>
  }
  directories?: {
    get(): string[]
    save(paths: string[]): Promise<void>
  }
  extraDetails?: (item: Item) => [labelKey: string, value: string][]
}
