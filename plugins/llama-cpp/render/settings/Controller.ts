// FlyEnv c39c72d plugins/llamacpp/render/settings and launchController.ts.
import { signal } from "nsh"
import { AlertDialog } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation, Service } from "../../../../src/bridge"
import { ModuleClient } from "../../../../src/bridge/ModuleClient"
import { notify } from "../../../../src/core/Notification"
import { confirm } from "../../../../src/components/UI"
import { LlamaCppT as T } from "../lang"
import { isGGUFShardPath, isStandaloneGGUFPath, managedReference, modelFileKey, type GGUFDescription } from "../../shared/modelFile"
import { clone, type LlamaCppSettingsV2, type FileFingerprint, type ModelFileRef, type ModelProfile, type RuntimeObservation, type ServiceSettings, type ValidationIssue } from "../../shared/settings"
import type { DeviceInfo, RuntimeCapabilities } from "../../shared/launchOptions"
import { validateProfileInput, validateServiceInput } from "../../shared/validation"
import { runtimeBackend } from "../../shared/runtime"
import type { LocalModel } from "../../shared/types"
import type { LegacyImportPlan, LegacyImportResult, LegacyImportSource, Operations as PluginOperations } from "../Wire"

type Section = "service" | "model"
type ReferenceRole = "projector" | "template" | "draft"
type LaunchRequest = { bin: string; modelKey?: string; service?: ServiceSettings; profile?: ModelProfile }
type Prepared = { bin: string; args: string[]; display: string; cwd: string; endpoint: string; environmentSources?: Record<string, string> }
type Report = { issues: ValidationIssue[]; prepared?: Prepared }
type LaunchState = { status: Service; current: Prepared | null; lastSuccess: Prepared | null }
type Observation = RuntimeObservation
export type { LegacyImportPlan }
export type LegacyImportSummary = Omit<LegacyImportResult, "selectedRuntime">
type Operations = PluginOperations & {
  modelRoot: { args: Record<string, never>; result: string }
  loadSettings: { args: Record<string, never>; result: LlamaCppSettingsV2 }
  saveService: { args: { value: ServiceSettings; expected: number }; result: LlamaCppSettingsV2 }
  saveProfile: { args: { value: ModelProfile; expected: number }; result: LlamaCppSettingsV2 }
  ensureProfile: { args: { key: string }; result: LlamaCppSettingsV2 }
  selectModel: { args: { key: string }; result: LlamaCppSettingsV2 }
  inspectModelReference: { args: { reference: ModelFileRef; role: ReferenceRole }; result: { fingerprint: FileFingerprint; description?: GGUFDescription } }
  createApiKeyFile: { args: { key: string }; result: string }
  runtimeCapabilities: { args: { bin: string }; result: RuntimeCapabilities }
  runtimeDevices: { args: { bin: string }; result: DeviceInfo[] }
  prepareLaunch: { args: LaunchRequest; result: Report }
  applyLaunch: {
    args: {
      bin: string; expectedServiceRevision: number; expectedProfileRevision: number
      expectedSelectedModelKey: string; expectedServiceGeneration?: number; expectedRunning?: boolean
    }
    result: { status: Service; warning?: string }
  }
  restoreLastLaunch: { args: { bin: string }; result: Service }
  launchState: { args: Record<string, never>; result: LaunchState }
  observeEndpoint: { args: { generation: number }; result: Observation }
}

export interface SettingsOwner {
  models(): LocalModel[]
  runtimes(): Installation[]
  currentRuntime(): Installation | undefined
  running(): boolean
  serviceState?(): Service | null
  refreshModels(): Promise<unknown>
  refreshImportedModels?(): Promise<unknown>
  refreshRuntimes?(selected?: string): Promise<unknown>
  onApplied(): Promise<unknown>
  openRepository(model: LocalModel): void
  active?(): boolean
  defaultModelsRoot?(): string
  onSnapshot?(settings: LlamaCppSettingsV2): void
  selectServiceModel?(model: LocalModel): Promise<boolean>
}

function draft<T>() {
  const value = signal<T | undefined>(undefined)
  let original: T | undefined
  let generation = 0
  const load = (next?: T) => {
    generation++
    original = next === undefined ? next : clone(next)
    value.set(original === undefined ? original : clone(original))
  }
  return {
    value, load,
    dirty: () => JSON.stringify(value()) !== JSON.stringify(original),
    reset: () => load(original),
    token: () => generation,
    change(update: (next: T) => void, replace = false) {
      const current = value()
      if (current === undefined) return
      const next = clone(current)
      update(next)
      if (replace) generation++
      value.set(next)
    },
  }
}

const errorText = (error: unknown) => error instanceof Error ? error.message : String(error)
const ensureValid = (issues: ValidationIssue[]) => {
  if (issues.length) throw new Error(issues.map(issue => issue.message).join("\n"))
}

export function settingsController(owner: SettingsOwner) {
  const client = new ModuleClient<Installation, Operations>("llama-cpp")
  const service = draft<ServiceSettings>()
  const profile = draft<ModelProfile>()
  const section = signal<Section>("service")
  const modelKey = signal("")
  const runtimeBin = signal("")
  const snapshot = signal<LlamaCppSettingsV2 | undefined>(undefined)
  const error = signal("")
  const busy = signal(false)
  const apiKey = signal("")
  const chatError = signal("")
  const root = signal("")
  const defaultRoot = () => owner.defaultModelsRoot?.() || root()
  const ready = () => owner.active?.() !== false
  const models = () => owner.models().filter(model => !isGGUFShardPath(model.path) &&
    (model.standalone ?? isStandaloneGGUFPath(model.path, model.repoId)))
  const model = () => models().find(item => modelFileKey(item) === modelKey())
  const runtime = () => owner.runtimes().find(item => item.bin === runtimeBin())
  const backend = () => runtimeBackend({ flag: runtime()?.components?.backend ?? "metal" })
  const selected = () => !!modelKey() && snapshot()?.selectedModelKey === modelKey()
  const dirty = () => service.dirty() || profile.dirty() || !!chatError()
  const publish = (settings: LlamaCppSettingsV2) => {
    if (!ready() || (snapshot()?.revision ?? 0) > settings.revision) return
    snapshot.set(settings)
    owner.onSnapshot?.(settings)
  }
  const loadService = () => service.load(snapshot()?.service)
  const loadModel = () => {
    profile.load(snapshot()?.modelProfiles[modelKey()])
    chatError.set("")
  }
  let initialization: Promise<void> | undefined
  function initialize() {
    if (initialization) return initialization
    initialization = Promise.resolve()
      .then(async () => {
        if (!snapshot()) await owner.refreshModels()
        publish(await client.specific("loadSettings", {}))
        if (!defaultRoot()) {
          try {
            const directory = await client.specific("modelRoot", {})
            if (ready()) root.set(directory)
          } catch (cause) {
            if (ready()) error.set(errorText(cause))
          }
        }
        if (!service.dirty()) loadService()
        if (!profile.dirty() && !chatError()) loadModel()
      })
      .catch(cause => { if (ready()) error.set(errorText(cause)) })
      .finally(() => { initialization = undefined })
    return initialization
  }

  async function exclusive(work: () => Promise<void>, reportError = (cause: unknown) => error.set(errorText(cause))) {
    if (busy() || !ready()) return false
    busy.set(true)
    error.set("")
    try {
      await work()
      return ready()
    } catch (cause) {
      if (ready()) reportError(cause)
      return false
    } finally {
      busy.set(false)
    }
  }

  async function commit(target: Section, captured?: LaunchRequest) {
    if (target === "service") {
      const value = captured ? captured.service : service.value()
      if (!value) return
      ensureValid(validateServiceInput(value))
      publish(await client.specific("saveService", { value, expected: value.revision }))
      if (ready()) {
        loadService()
        void owner.refreshModels().catch(cause => { if (ready()) error.set(errorText(cause)) })
      }
    } else {
      const value = captured ? captured.profile : profile.value()
      if (!value) return
      if (chatError()) throw new Error(chatError())
      ensureValid(validateProfileInput(value))
      publish(await client.specific("saveProfile", { value, expected: value.revision }))
      if (ready()) loadModel()
    }
  }
  const save = () => exclusive(async () => {
    await commit(section())
    if (ready()) notify(undefined, T("saved"))
  })
  const discard = () => {
    if (busy()) return
    if (section() === "service") {
      apiKey.set("")
      loadService()
    }
    else loadModel()
    error.set("")
  }
  let leaving: Promise<boolean> | undefined
  function canLeave(): Promise<boolean> {
    if (leaving) return leaving
    if (busy()) return Promise.resolve(false)
    if (!dirty()) return Promise.resolve(true)
    const current = section()
    leaving = AlertDialog.show({
      title: T(current === "service" ? "serviceSettings" : "modelSettings"),
      description: T("unsaved"),
      actions: [
        { id: "save", label: T("save"), role: "default" },
        { id: "discard", label: T("discard"), role: "destructive" },
        { id: "continue", label: T("continueEditing"), role: "cancel" },
      ],
      closeOnEscape: true,
    }).then(async result => {
      if (!ready() || section() !== current) return false
      if (result.action === "discard") {
        discard()
        return true
      }
      return result.action === "save" && await save()
    }, cause => {
      if (ready()) error.set(errorText(cause))
      return false
    }).finally(() => { leaving = undefined })
    return leaving
  }

  async function applyLegacyImport(token: string) {
    let result: LegacyImportResult | undefined
    let failure: unknown
    let refreshErrors: string[] = []
    await exclusive(async () => {
      if (initialization) await initialization
      if (!ready()) return
      if (dirty()) throw new Error(T("unsaved"))
      const imported = await client.specific("applyLegacyImport", { token })
      result = imported
      if (!ready()) return

      const refresh = await Promise.allSettled([
        Promise.resolve().then(() => owner.refreshImportedModels ? owner.refreshImportedModels() : owner.refreshModels()),
        Promise.resolve().then(() => owner.refreshRuntimes?.(imported.selectedRuntime)),
      ])
      const labels = [T("models"), T("runtime")]
      refreshErrors = refresh.flatMap((item, index) => {
        if (item.status === "rejected") return [labels[index] + " · " + errorText(item.reason)]
        return item.value === false ? [labels[index]] : []
      })
      if (!ready()) return
      try { publish(await client.specific("loadSettings", {})) }
      catch (cause) { refreshErrors.push(T("settings") + " · " + errorText(cause)) }
      if (!ready()) return

      const preferredModel = snapshot()?.selectedModelKey
      const available = models()
      const nextModel = available.find(item => modelFileKey(item) === preferredModel) ?? model() ?? available[0]
      modelKey.set(nextModel ? modelFileKey(nextModel) : "")
      runtimeBin.set(owner.currentRuntime()?.bin ?? runtime()?.bin ?? owner.runtimes()[0]?.bin ?? "")
      loadService()
      loadModel()
    }, cause => { failure = cause })
    if (!result) throw failure ?? new Error(T("legacyImportUnavailable"))
    return { result, refreshErrors }
  }

  async function openModel(key?: string, projectorKey?: string) {
    if (!await canLeave()) return false
    return await exclusive(async () => {
      if (!snapshot()) publish(await client.specific("loadSettings", {}))
      const wanted = key ?? (modelKey() || snapshot()?.selectedModelKey || undefined)
      const available = models()
      const item = available.find(item => modelFileKey(item) === wanted) ??
        (key === undefined ? available[0] : undefined)
      if (key !== undefined && !item) throw new Error(T("noLocalModels"))
      const nextKey = item ? modelFileKey(item) : ""
      if (nextKey) publish(await client.specific("ensureProfile", { key: nextKey }))
      if (!ready()) return
      runtimeBin.set(runtime()?.bin ?? owner.currentRuntime()?.bin ?? owner.runtimes()[0]?.bin ?? "")
      modelKey.set(nextKey)
      loadModel()
      if (projectorKey) {
        const projector = owner.models().find(file => modelFileKey(file) === projectorKey)
        if (projector) profile.change(next => {
          next.multimodal.mode = "projector"
          next.multimodal.projector = managedReference(projector)
        })
      }
      apiKey.set("")
      section.set("model")
    })
  }
  async function chooseSection(value: string) {
    if (value === section() || (value !== "model" && value !== "service")) return
    if (value === "model") {
      await openModel()
      return
    }
    if (await canLeave() && ready()) {
      loadService()
      section.set(value)
    }
  }

  async function setServiceModel() {
    const item = model()
    if (!item || !await canLeave()) return
    await exclusive(async () => {
      if (owner.selectServiceModel) {
        if (!await owner.selectServiceModel(item)) return
        publish(await client.specific("loadSettings", {}))
      } else {
        publish(await client.specific("selectModel", { key: modelFileKey(item) }))
      }
      loadModel()
    })
  }
  function request(bin: string): LaunchRequest {
    const target = section()
    return target === "service"
      ? { bin, service: service.value() }
      : { bin, modelKey: modelKey(), profile: profile.value() }
  }
  const preview = (bin: string) => client.specific("prepareLaunch", request(bin))
  async function apply() {
    const current = owner.currentRuntime()
    if (!current || (section() === "model" && (!selected() || runtimeBin() !== current.bin))) return
    const target = section()
    await exclusive(async () => {
      if (target === "model" && chatError()) throw new Error(chatError())
      const previous = snapshot()
      const key = previous?.selectedModelKey
      if (!previous || !key || !previous.modelProfiles[key]) throw new Error(T("noLocalModels"))
      const status = owner.serviceState?.()
      const captured: LaunchRequest = {
        bin: current.bin,
        modelKey: key,
        service: clone(target === "service" ? service.value() ?? previous.service : previous.service),
        profile: clone(target === "model" ? profile.value() ?? previous.modelProfiles[key] : previous.modelProfiles[key]),
      }
      const plan = await client.specific("prepareLaunch", captured)
      if (!plan.prepared) throw new Error(plan.issues.map(issue => issue.message).join("\n"))
      if (!ready() || owner.currentRuntime()?.bin !== current.bin) return
      await commit(target, captured)
      if (!ready()) return
      try {
        const saved = snapshot()
        if (!saved?.modelProfiles[key]) throw new Error(T("noLocalModels"))
        const result = await client.specific("applyLaunch", {
          bin: current.bin,
          expectedSelectedModelKey: key,
          expectedServiceRevision: target === "service" ? saved.service.revision : previous.service.revision,
          expectedProfileRevision: target === "model" ? saved.modelProfiles[key].revision : previous.modelProfiles[key].revision,
          expectedServiceGeneration: status?.generation,
          expectedRunning: status ? status.state === "running" : undefined,
        })
        if (result.warning && ready()) notify(T("applied"), result.warning, true)
        else if (ready()) notify(undefined, T("applied"))
      } catch (cause) {
        throw new Error(T("saved") + " · " + errorText(cause))
      } finally {
        if (ready()) await owner.onApplied().catch(cause => notify(undefined, errorText(cause), true))
      }
    })
  }

  const chooseDirectory = () => exclusive(async () => {
    const path = await FlyEnv.chooseConfigDirectory(service.value()?.modelsDirectory ?? defaultRoot())
    if (path && ready()) service.change(next => { next.modelsDirectory = path })
  })
  const createKey = () => exclusive(async () => {
    const key = apiKey()
    if (key.length < 16) return
    const path = await client.specific("createApiKeyFile", { key })
    if (ready()) {
      apiKey.set("")
      service.change(next => { next.apiKeyFile = path })
    }
  })
  const generateKey = () => apiKey.set(Array.from(globalThis.crypto.getRandomValues(new Uint8Array(32)),
    byte => byte.toString(16).padStart(2, "0")).join(""))
  async function inspectReference(path: string, role: ReferenceRole, set: (ref: ModelFileRef) => void) {
    const token = profile.token()
    const match = owner.models().find(item => item.localPath === path)
    const reference: ModelFileRef = match
      ? managedReference(match)
      : { kind: "external", path, allowUnverified: true }
    const result = await client.specific("inspectModelReference", { reference, role })
    if (!ready() || profile.token() !== token) return
    if (role !== "template" && reference.kind === "external" &&
      (!result.description || result.description.role === "unknown") &&
      !await confirm(T(role === "draft" ? "draftFile" : "projector"), T("sourceUnknown"))) return
    if (ready() && profile.token() === token) set({ ...reference, fingerprint: result.fingerprint })
  }
  const chooseFile = (role: ReferenceRole, set: (ref: ModelFileRef) => void) =>
    exclusive(async () => {
      const token = profile.token()
      const path = await FlyEnv.chooseProjectLaunchFile()
      if (path && ready() && profile.token() === token) await inspectReference(path, role, set)
    })
  const moveProjector = (path: string, set: (ref: ModelFileRef) => void) =>
    exclusive(() => inspectReference(path, "projector", set))

  const restore = (bin: string, display?: string) => exclusive(async () => {
    if (!await confirm(T("restoreLast"), [T("restoreConfirm"), display].filter(Boolean).join("\n\n"))) return
    try { await client.specific("restoreLastLaunch", { bin }) }
    finally { if (ready()) await owner.onApplied() }
  })

  return {
    owner, service, profile, snapshot, section, defaultRoot, modelKey, runtimeBin, runtime, models, model, backend, selected,
    dirty, busy, error, chatError, apiKey, initialize, canLeave, openModel, chooseSection,
    save, discard, apply, setServiceModel, chooseDirectory, createKey, generateKey, chooseFile, moveProjector, restore, preview,
    planLegacyImport: (source: LegacyImportSource) => client.specific("planLegacyImport", source),
    cancelLegacyImport: (token: string) => client.specific("cancelLegacyImport", { token }),
    applyLegacyImport,
    capabilities: (bin: string) => client.specific("runtimeCapabilities", { bin }),
    devices: (bin: string) => client.specific("runtimeDevices", { bin }),
    launchState: () => client.specific("launchState", {}),
    observe: (generation: number) => client.specific("observeEndpoint", { generation }),
  }
}

export type Settings = ReturnType<typeof settingsController>
export type { LaunchState, Observation, Report }
