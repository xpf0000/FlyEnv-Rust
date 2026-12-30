import { signal } from "nsh"
import { resumeNative } from "../../bridge/SelectedFiles"
import { BackendError, request, type WindowsElevationMethod as Method, type WindowsPrivilegeSnapshot as Snapshot } from "../../bridge"
import { messageError, messageWarning, messageSuccess, showHelperNotice } from "../../core/Notification"
import { helper } from "./Controller"
import { label } from "./lang"
import { sanitizeWindowsPrivilegeReason, type WindowsPrivilegeChoice as Choice } from "./Reason"

export interface WindowsRuntime {
  snapshot(): Promise<Snapshot>
  save(method: Method, choiceId?: string): Promise<Snapshot>
  cancel(choiceId: string): Promise<unknown>
  disable(): Promise<unknown>
  repair(): Promise<boolean>
  recover(): Promise<boolean>
  login?(enabled: boolean, choiceId?: string): Promise<boolean>
  resumeFile?: typeof resumeNative
}

const native: WindowsRuntime = {
  snapshot: () => request("settings.windowsPrivilege"),
  save: (method,choiceId) => request("settings.selectWindowsPrivilege",{method, choiceId}),
  cancel: choiceId => request("settings.cancelWindowsPrivilege",{choiceId}),
  disable: () => request("settings.disableWindowsHelper"),
  repair: () => helper.repair(true),
  recover: () => request("settings.windowsRecoverDataDirectory"),
  resumeFile: resumeNative,
  login: (enabled, choiceId) => request("settings.windowsSetLoginItem", {enabled, choiceId}),
}

// Reading a choice has no timeout. Only outstanding requests own timers.
function timed<T>(task: Promise<T>) {
  let timer: ReturnType<typeof setTimeout>
  return Promise.race([task, new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(Error(label("windowsPrivilege.timeout"))), 360000)
  })]).finally(() => clearTimeout(timer))
}

export function createWindowsPrivilege(runtime: WindowsRuntime) {
  const state = signal<Snapshot>({method:null,choiceVersion:0,revision:0,elevated:false,recovery:null,choiceId:null})
  const choice = signal<Choice | null>(null)
  const busy = signal(false)
  const directoryReady = signal(false)
  let disposed = false
  let active: { key: string, result: Promise<void> } | undefined
  let waiting: { id: string, resolve(approved:boolean):void, result:Promise<boolean> } | undefined
  const method = () => state().choiceVersion === 1 ? state().method : null
  function complete(id: string, approved: boolean) {
    if (waiting?.id !== id) return
    const current = waiting
    waiting = undefined
    choice.set(null)
    current.resolve(approved)
  }
  function showChoice(value: Choice) {
    if (disposed) return Promise.resolve(false)
    if (waiting?.id === value.id) return waiting.result
    if (waiting) complete(waiting.id,false)
    let resolve!: (value:boolean) => void
    const result = new Promise<boolean>(finish => { resolve = finish })
    waiting = {id:value.id,resolve,result}
    choice.set({id:value.id,operation:value.operation,reason:sanitizeWindowsPrivilegeReason(value.reason)})
    return result
  }
  function apply(snapshot: Snapshot) {
    if (snapshot.revision < state().revision) return false
    state.set(snapshot)
    if (waiting && !snapshot.choiceId && method()) complete(waiting.id,true)
    return true
  }
  function exclusive(key: string, operation: () => Promise<void>): Promise<void> {
    if (active) return key === active.key ? active.result : Promise.reject(Error(label("windowsPrivilege.busy")))
    busy.set(true)
    const result = operation().finally(() => {
      active = undefined
      busy.set(false)
    })
    active = {key,result}
    return result
  }
  function select(value: Method, choiceId?: string) {
    if (choiceId && waiting?.id !== choiceId) return Promise.resolve()
    return exclusive(JSON.stringify([value,choiceId]), async () => {
      // The original dialog returns the selected method and closes before
      // saving. Only the later durable snapshot releases the waiting work.
      if (choiceId) choice.set(null)
      let snapshot: Snapshot
      try {
        snapshot = await timed(runtime.save(value,choiceId))
        if (!apply(snapshot) || method() !== value) {
          if (choiceId && waiting?.id === choiceId) throw Error(label("windowsPrivilege.failed"))
          return
        }
      } catch (error) {
        if (choiceId && waiting?.id === choiceId) {
          complete(choiceId,false)
          await timed(runtime.cancel(choiceId)).catch(() => {})
        }
        throw error
      }
      if (value === "uac") {
        try { await timed(runtime.disable()) }
        catch (error) {
          showHelperNotice(() => messageWarning("", label("windowsPrivilege.disableFailed") + " " + privilegeDetail(error)))
        }
      } else if (!choiceId && !snapshot.elevated && await runtime.repair()) {
        showHelperNotice(() => messageSuccess("helper.windowsPrivilege.helperReady"))
      }
    })
  }
  function disable() {
    return exclusive("disable",async () => { await timed(runtime.disable()) })
  }
  async function cancel(id:string) {
    if (waiting?.id !== id || busy()) return
    complete(id,false)
    await timed(runtime.cancel(id))
  }
  async function authorize(error: unknown, code: string, allowed: string[]): Promise<string> {
    if (!(error instanceof BackendError) || error.code !== code) throw error
    let prompt: Choice | undefined
    try { prompt = JSON.parse(error.message) as Choice } catch {}
    if (!prompt || typeof prompt.id !== "string" || !/^(?:login|hosts|file|data|path|certificate|shell)-\d+-\d+$/.test(prompt.id) ||
        !allowed.includes(prompt.operation)) throw new Error(label("windowsPrivilege.failed"))
    if (!method() && !await showChoice(prompt))
      throw new BackendError("windows_choice_cancelled", label("cancel"))
    return prompt.id
  }

  async function login(enabled: boolean, commit: (value: boolean) => Promise<void>) {
    if (!runtime.login) throw Error(label("windowsPrivilege.failed"))
    let confirmed: boolean
    try {
      confirmed = await timed(runtime.login(enabled))
    } catch (error) {
      const id = await authorize(error, "windowsLoginChoice", ["tools/setAutoStartWin"])
      confirmed = await timed(runtime.login(enabled, id))
    }
    if (confirmed !== true) throw Error(label("windowsPrivilege.failed"))
    await commit(enabled)
  }

  // Edits and SDK-created projects are durable. Cancelling only withdraws
  // their environment change. Ordinary additions wait for installation.
  async function shell<T>(
    error:unknown, resolve:(ticket:string,cancel:boolean)=>Promise<T>, directoryWarning:(message:string)=>void,
  ): Promise<T|undefined> {
    if (!(error instanceof BackendError) || error.code !== "windowsShellChoice") throw error
    let ticket:unknown
    try { ticket = JSON.parse(error.message).ticket } catch {}
    if (typeof ticket !== "string" || !/^[0-9a-f]{32}$/.test(ticket))
      throw new Error(label("windowsPrivilege.failed"))
    try {
      await authorize(error,"windowsShellChoice",["tools/installFlyEnvPowerShellIntegration"])
    } catch (declined) {
      if (!(declined instanceof BackendError) || declined.code !== "windows_choice_cancelled") throw declined
      try { return await resolve(ticket,true) } catch (withdrawn) {
        if (withdrawn instanceof BackendError && withdrawn.code === "windows_choice_cancelled") return undefined
        if (withdrawn instanceof BackendError && withdrawn.code === "windows_shell_directory_warning") {
          directoryWarning(withdrawn.message)
          return undefined
        }
        throw withdrawn
      }
    }
    return resolve(ticket,false)
  }

  function fileTicket(error: BackendError): string {
    let token: unknown
    try { token = JSON.parse(error.message).ticket } catch {}
    if (typeof token !== "string" || !/^[0-9a-f]{32}$/.test(token)) throw Error(label("windowsPrivilege.failed"))
    return token
  }
  // The native picker has already closed. Only its opaque ticket can
  // finish the operation, even if multiple requests share one choice.
  async function picked(error: BackendError, resolve: (ticket: string, cancel: boolean) => Promise<string | null>) {
    if (error.code !== "windowsPickedFileChoice") throw error
    const token = fileTicket(error)
    try {
      await authorize(error, "windowsPickedFileChoice", ["tools/readFileByRoot", "tools/writeBufferBase64ByRoot"])
    } catch (declined) {
      await resolve(token, true)
      if (declined instanceof BackendError && declined.code === "windows_choice_cancelled") return null
      throw declined
    }
    return resolve(token, false)
  }

  // A serialized site registration is already committed. Retry only the
  // native certificate ticket, never a site save or an uncertain import.
  async function certificate(operation: () => Promise<boolean>) {
    try { return await operation() } catch (error) {
      await authorize(error, "windowsCertificateChoice", ["host/sslAddTrustedCert","host/sslFindCertificate"])
      return operation()
    }
  }
  // Only a refused ordinary open can issue this choice. Commit retains its
  // original expiring ticket. Never repeat a dispatched or uncertain operation.
  async function hosts<T>(operation: () => Promise<T>): Promise<T> {
    try { return await operation() } catch (error) {
      await authorize(error, "windowsHostsChoice", ["tools/readFileByRoot", "tools/writeFileByRoot"])
      return operation()
    }
  }
  // A native continuation owns the denied read or write, including any
  // validated revision. Choosing a method never repeats the ordinary phase.
  async function file<T>(operation: () => Promise<T>): Promise<T> {
    try { return await operation() } catch (error) {
      if (!(error instanceof BackendError) || error.code !== "windowsFileChoice" || !runtime.resumeFile) throw error
      const ticket = fileTicket(error)
      try {
        await authorize(error, "windowsFileChoice", ["tools/readFileByRoot", "tools/writeFileByRoot"])
      } catch (declined) {
        await runtime.resumeFile(ticket, true)
        throw declined
      }
      const result = await runtime.resumeFile(ticket, false)
      if (result === null) throw Error(label("windowsPrivilege.failed"))
      return JSON.parse(result) as T
    }
  }
  // The first request can only ask for a method before dispatch. Capture
  // the same immutable list and expected raw PATH for the accepted retry.
  async function machinePath(operation: () => Promise<boolean>) {
    try { return await operation() } catch (error) {
      await authorize(error, "windowsPathChoice", ["tools/setSystemPath"])
      return operation()
    }
  }
  // A command may already have prepared a junction or wrapper. Resume
  // only the retained native plan, never restart that preparation.
  async function command<T>(start:()=>Promise<T>,resume:(id:string)=>Promise<T>) {
    try { return await start() } catch (error) {
      const id=await authorize(error,"windowsCommandChoice",["tools/setSystemPath","tools/setSystemEnv"])
      return resume(id)
    }
  }
  let initialization: Promise<boolean> | undefined
  function initialize() {
    // The actual directory owner asks only after a denied ordinary operation.
    // A saved choice or an elevated token permits the pending operation directly.
    if (directoryReady()) return Promise.resolve(true)
    initialization ??= (async () => {
      const snapshot = await timed(runtime.snapshot())
      if (!apply(snapshot) || disposed) return false
      if (snapshot.recovery && !snapshot.elevated && !method()) {
        if (!snapshot.choiceId || !await showChoice({
          id:snapshot.choiceId,operation:"tools/ensureFlyEnvDataDirectory",
          reason:{items:[{kind:"ensureFlyEnvDataDirectory", target:snapshot.recovery}]},
        })) return false
      }
      if (snapshot.recovery) {
        // This promise owns the notification as well as the operation. All
        // startup readers join it. A choice or Helper request is already
        // handled at the bridge and must not cause a second dialog here.
        try { await timed(runtime.recover()) }
        catch (error) {
          const code = error instanceof BackendError ? error.code : ""
          if (!disposed && !["helperUnavailable","windows_authorization_required","windows_choice_cancelled"].includes(code)) {
            const key = code === "helper_binary_missing" ? "helperBinaryMissing" : "dataDirectoryRecoveryFailed"
            showHelperNotice(() => messageError(label(key), ""))
          }
          return false
        }
      }
      if (disposed) return false
      directoryReady.set(true)
      return true
    })().finally(() => { initialization = undefined })
    return initialization
  }
  return { state,method,choice,busy,initialize,apply,select,disable,cancel,showChoice,hosts,file,picked,certificate,shell,login,machinePath,command,directoryReady,
    canRequestInstall: () => !disposed && !state().elevated && method() === "helper" && !busy(),
    dismissChoice: (id:string) => complete(id,false),
    dispose() { disposed = true; if (waiting) complete(waiting.id,false) },
  }
}
function privilegeDetail(error: unknown) {
  const reason = error instanceof Error ? error.message : String(error ?? "")
  return reason || label("windowsPrivilege.failed")
}
export function privilegeError(error: unknown) {
  showHelperNotice(() => messageError(privilegeDetail(error), ""))
}
export type WindowsController = ReturnType<typeof createWindowsPrivilege>
export const windowsPrivilege = createWindowsPrivilege(native)
