import { FlyEnv } from "flyenv-native"
import {
  request,
  type ConfigFile,
  type Download,
  type Installation,
  type LogChunk,
  type Service,
  type Version,
} from "./index"

export class ModuleClient<Item extends Installation = Installation> {
  constructor(private readonly moduleId: string) {}

  private call<T>(name: string, args: Record<string, unknown> = {}) {
    return request<T>(this.moduleId + "." + name, args)
  }

  specific<T>(name: string, args: Record<string, unknown> = {}) {
    return this.call<T>("ext." + name, args)
  }

  scan = (dirs: string[]) => this.call<Item[]>("scan", { dirs })
  status = () => this.call<Service>("status")
  control = (action: "start" | "stop" | "restart", bin: string) =>
    this.call<Service>(action, { bin })
  check = (bin: string) => this.call<{ output: string }>("check", { bin })
  catalog = () => this.call<Version[]>("catalog")
  download = (args: Readonly<{ version: string }>) => this.call<Download>("download", args)
  cancel = () => this.call<Download>("cancel")
  uninstall = (args: Readonly<{ version: string; confirmed: true }>) =>
    this.call<{ removed: string }>("uninstall", args)
  readConfig = () => this.call<ConfigFile>("configRead")
  saveConfig = (text: string, revision: string) =>
    this.call<ConfigFile>("configSave", { text, revision })
  readLog = (kind: string, cursor?: Record<string, unknown>) =>
    this.call<LogChunk>("logs", { kind, cursor })
  clearLog = (kind: string) => this.call<LogChunk>("logClear", { kind })
  watchDownload = (receive: (snapshot: Download) => void) =>
    FlyEnv.watchTransfer(this.moduleId, (raw) => receive(JSON.parse(raw) as Download))
}
