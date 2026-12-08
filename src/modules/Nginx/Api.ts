import { FlyEnv } from "flyenv-native"
import { request, type Installation as InstalledItem, type Download } from "../../bridge"

export interface Installation extends InstalledItem {
  configPath: string
  accessLog: string
  errorLog: string
}
export const nginx = <T>(route: string, args: Record<string, unknown> = {}) =>
  request<T>("nginx." + route, args)
export function watchDownload(listener: (snapshot: Download) => void): () => void {
  return FlyEnv.watchDownload((raw) => listener(JSON.parse(raw) as Download))
}
