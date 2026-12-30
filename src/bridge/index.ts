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

// Fork Helper.ts keeps the rejected operation's cause for diagnostics. Only
// the display string is localized, without an extra "Error:" when interpolated.
class HelperInstallRequiredError extends BackendError {
  constructor(cause: BackendError, causeCode?: string) {
    super(cause.code, t("helper.needInstallHelper"))
    this.cause = causeCode ? new BackendError(causeCode, cause.message) : cause
  }
  toString() { return this.message }
}

// A successful save or launch can carry a second, failed operation. Its
// owner decides whether to offer installation after keeping the receipt.
export function helperOperationError(message: string, needsHelper?: boolean): Error {
  return needsHelper
    ? new HelperInstallRequiredError(new BackendError("helperUnavailable", message))
    : new Error(message)
}

// Report only a definite, pre-dispatch failure. A lost reply is never a
// request to reinstall or replay the original operation.
let unavailable: ((reason: string) => void) | undefined
export function onHelperUnavailable(handler: (reason: string) => void) {
  unavailable = handler
}

export async function request<T>(route: string, args: object | boolean = {}, interactive = true): Promise<T> {
  try {
    const result = await FlyEnv.request(route, JSON.stringify(args))
    return JSON.parse(result) as T
  } catch (error) {
    throw nativeFailure(error, interactive)
  }
}

// Use on the first boundary crossing only. An existing BackendError from
// request() has already notified the interactive helper owner.
export function nativeFailure(error: unknown, interactive = true): BackendError {
  if (error instanceof BackendError) return error
  const failure = backendError(error)
  if (interactive && failure.code === "helperUnavailable") unavailable?.(failure.code)
  return failure
}

export function backendError(error: unknown): BackendError {
  const raw = error instanceof Error ? error.message : String(error)
  let parsed: Partial<WireError> = {}
  try {
    parsed = JSON.parse(raw.slice(raw.indexOf("{")))
  } catch {
    /* Unstructured native error. */
  }
  const code = parsed.code || "native_error"
  // A store write or verification failure may have its own actionable diagnostic.
  if ((code === "storageInUse" && parsed.message === "The original FlyEnv data is in use. Quit it and reopen FlyEnv.") ||
      (code === "desktopStorage" && parsed.message === "Unable to read the existing FlyEnv store"))
    return new BackendError(code, t(code))
  if (code === "packageInUse" || code === "serviceInUse")
    return new BackendError(code, t(code))
  // A terminal IPC response may carry an explicitly empty error message.
  // Never print the serialized envelope in the installation dialog.
  const failure = new BackendError(code, code === "terminal" ? parsed.message ?? raw : parsed.message || raw)
  // Legacy replies share helperUnavailable with Windows provider failures
  // and partial FTP saves. Match only the bare Unix pre-dispatch reasons.
  // syncAfterHelper retains siteNetwork to prevent a second request.
  const reason = parsed.causeCode
  const installRequired = (reason && [
    "helper_key_missing", "helper_key_invalid", "helper_unreachable", "helper_pipe_unreachable",
    "helper_signature_invalid", "helper_version_mismatch", "helper_health_invalid",
  ].includes(reason)) || [
    "FlyEnv Helper authorization or connection unavailable",
    "The FlyEnv Helper is not installed",
    "Pure-FTPd requires the authorized FlyEnv macOS Helper for this account.",
    "Pure-FTPd requires the authorized FlyEnv Linux Helper for this account.",
  ].includes(failure.message)
  if ((code === "helperUnavailable" || code === "siteNetwork") && installRequired) {
    return new HelperInstallRequiredError(failure, reason)
  }
  return failure
}
