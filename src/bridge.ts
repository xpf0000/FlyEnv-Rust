import { FlyEnv } from "flyenv-native"

export class BackendError extends Error {
  constructor(
    public code: string,
    message: string,
  ) {
    super(message)
  }
}

export async function request<T>(route: string, args: Record<string, unknown> = {}): Promise<T> {
  try {
    const result = await FlyEnv.request(route, JSON.stringify(args))
    return JSON.parse(result) as T
  } catch (error) {
    const raw = error instanceof Error ? error.message : String(error)
    let parsed: { code?: string; message?: string } = {}
    try {
      parsed = JSON.parse(raw.slice(raw.indexOf("{")))
    } catch {
      /* Unstructured native error. */
    }
    throw new BackendError(parsed.code || "native_error", parsed.message || raw)
  }
}
export const nginx = <T>(route: string, args: Record<string, unknown> = {}) =>
  request<T>("nginx." + route, args)
export interface Installation {
  bin: string
  version: string
  source: string
  inPath: boolean
  aliases: string[]
  installDir: string
  configPath: string
  accessLog: string
  errorLog: string
}
export interface Service {
  state: string
  pid: number | null
  bin: string | null
  error: string | null
}
export interface Version {
  version: string
  url: string
  installed: boolean
}
export interface Download {
  state: string
  version: string
  bytes: number
  total: number | null
  speed: number
  percent: number | null
  error: string | null
}
export interface ConfigFile {
  path: string
  text: string
  revision: string
}
export interface LogChunk {
  path: string
  text: string
  cursor: Record<string, unknown>
  reset: boolean
  exists: boolean
}

export function watchDownload(listener: (snapshot: Download) => void): () => void {
  return FlyEnv.watchDownload((raw) => listener(JSON.parse(raw) as Download))
}
