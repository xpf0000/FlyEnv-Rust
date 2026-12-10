import type { LogKind, Operations } from "./Wire"
import type { Installation as InstalledItem } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"

export interface Installation extends InstalledItem {
  configPath: string
  accessLog: string
  errorLog: string
}
export const nginx = new ModuleClient<Installation, Operations>("nginx")

export const nginxPaths = {
  prefix: () => nginx.specific("prefix", {}),
  log: (kind: LogKind) => nginx.specific("logPath", { kind }),
}
