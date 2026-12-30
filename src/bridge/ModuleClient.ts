import { importSelected } from "./SelectedFiles"
import { FlyEnv } from "flyenv-native"
import {
  request,
  BackendError,
  type InstalledList,
  type InstalledQuery,
  type ConfigFile,
  type Download,
  type Installation,
  type BrewUpgradeCatalog,
  type BrewUpdatesRequest,
  type PackageCatalog,
  type CatalogPart,
  type CatalogQuery,
  type PackageManagers,
  type LogChunk,
  type LogCursor,
  type Service,
  type Version,
  type VersionRemoval,
} from "./index"

type Operation = { args: object; result: unknown }
export class ModuleClient<
  Item extends Installation = Installation,
  Operations extends Record<keyof Operations, Operation> = Record<never, never>,
> {
  constructor(private readonly moduleId: string) {}

  private call<T>(name: string, args: object | boolean = {}, interactive = true) {
    return request<T>(this.moduleId + "." + name, args, interactive)
  }

  specific<K extends keyof Operations & string>(name: K, args: Operations[K]["args"]) {
    return this.call<Operations[K]["result"]>("ext." + name, args)
  }

  scanReport = async (dirs: string[], force = true) => {
    const query: InstalledQuery = { targets: [{ module: this.moduleId, dirs }], mode: force ? "refresh" : "load" }
    const [list] = await request<InstalledList[]>("application.installed", query)
    return {
      items: list.items as Item[],
      issues: list.issues,
      error: list.error && new BackendError(list.error.code, list.error.message),
    }
  }
  openInstallation = (bin: string) => FlyEnv.openInstallation(this.moduleId, bin)
  chooseScanDirectory = (showHidden?: boolean) => FlyEnv.chooseScanDirectory(this.moduleId, showHidden)
  scan = async (dirs: string[], force = true): Promise<Item[]> => {
    const result = await this.scanReport(dirs, force)
    if (result.error) throw result.error
    return result.items
  }
  status = () => this.call<Service>("status")
  control = (action: "start" | "stop" | "restart", bin: string, interactive = true) =>
    this.call<Service>(action, { bin }, interactive)
  startVersion = (bin: string, interactive = true) => this.call<Service>("startVersion", { bin }, interactive)
  stopVersion = (bin: string, interactive = true) => this.call<Service>("stopVersion", { bin }, interactive)
  restartSaved = (bin: string, generation: number) =>
    this.call<Service>("restartSaved", { bin, generation })
  check = (bin: string) => this.call<{ output: string }>("check", { bin })
  packageManagers = () => this.call<PackageManagers>("packageManagers")
  packageCatalog = (source: "brew" | "port", part?: CatalogPart) =>
    this.call<PackageCatalog>("packageCatalog", { source, part } satisfies CatalogQuery)
  brewUpdates = (managerPath: string, names: string[], relatedBin?: string) =>
    this.call<BrewUpgradeCatalog>("brewUpdates", { managerPath, names, relatedBin } satisfies BrewUpdatesRequest)
  catalog = () => this.call<Version[]>("catalog")
  removalIdentity = (version: string) => this.call<string | null>("removalIdentity", { version })
  download = (args: Readonly<{ version: string }>) => this.call<Download>("download", args)
  cancel = () => this.call<Download>("cancel")
  uninstall = (args: Readonly<VersionRemoval & { confirmed: true }>) =>
    this.call<{ removed: string; warning?: string }>("uninstall", args)
  private modeWrite = Promise.resolve()
  configTools = {
    reveal: () => FlyEnv.revealConfig(this.moduleId),
    importFile: () => importSelected(() => FlyEnv.importConfig()),
    exportFile: (name: string, text: string, filter?: string) => FlyEnv.exportConfig(name, text, filter),
    defaults: () => this.call<string | null>("configDefault"),
    readMode: () => this.modeWrite.then(() => this.call<boolean>("configMode")),
    setMode: (common: boolean) => {
      const saved = this.modeWrite.then(() => this.call<boolean>("configSetMode", common))
      this.modeWrite = saved.then(() => {}, () => {})
      return saved
    },
  }
  configToolsFor(target: string, showHidden?: boolean) {
    return {
      ...this.configTools,
      ...(showHidden ? {
        importFile: () => importSelected(() => FlyEnv.importConfig(true)),
        exportFile: (name: string, text: string, filter?: string) => FlyEnv.exportConfig(name, text, filter, true),
      } : {}),
      reveal: () => FlyEnv.revealConfig(this.moduleId, target),
      defaults: () => this.call<string | null>("configDefault", { target }),
    }
  }
  readConfig = (target?: string) => this.call<ConfigFile>("configRead", { target })
  saveConfig = (text: string, revision: string) =>
    this.call<ConfigFile>("configSave", { text, revision })
  readLog = (kind: string, cursor?: LogCursor) =>
    this.call<LogChunk>("logs", { kind, cursor })
  revealLog = (kind: string) => FlyEnv.revealLog(this.moduleId, kind)
  clearLog = (kind: string, expectedId?: string) => this.call<LogChunk>("logClear", { kind, expectedId })
  clearConfirmedLog = (kind: string, cursor?: LogCursor) => {
    if (!cursor?.id) throw new BackendError("conflict", "Log file changed before clearing")
    return this.clearLog(kind, cursor.id)
  }
  watchDownload = (receive: (snapshot: Download) => void) =>
    FlyEnv.watchTransfer(this.moduleId, (raw) => receive(JSON.parse(raw) as Download))
}
