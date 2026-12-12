import type { WireError } from "./Wire"
export type * from "./Wire"
import { t } from "../lang"
import { FlyEnv } from "flyenv-native"

export class BackendError extends Error {
  constructor(
    public code: string,
    message: string,
  ) {
    super(message)
  }
}

export async function request<T>(route: string, args: object | boolean = {}): Promise<T> {
  try {
    const result = await FlyEnv.request(route, JSON.stringify(args))
    return JSON.parse(result) as T
  } catch (error) {
    const raw = error instanceof Error ? error.message : String(error)
    let parsed: Partial<WireError> = {}
    try {
      parsed = JSON.parse(raw.slice(raw.indexOf("{")))
    } catch {
      /* Unstructured native error. */
    }
    const code = parsed.code || "native_error"
    if (code === "packageInUse" || code === "serviceInUse")
      throw new BackendError(code, t(code))
    throw new BackendError(code, parsed.message || raw)
  }
}
