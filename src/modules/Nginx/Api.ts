import type { Installation as InstalledItem } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"

export interface Installation extends InstalledItem {
  configPath: string
  accessLog: string
  errorLog: string
}
export const nginx = new ModuleClient<Installation>("nginx")
