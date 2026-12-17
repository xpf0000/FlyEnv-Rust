// FlyEnv c39c72d plugins/llamacpp/render/{Module.ts,aside.vue,Index.vue}.
import { signal } from "nsh"
import type { Installation, Service } from "../../../src/bridge"
import { ModuleClient } from "../../../src/bridge/ModuleClient"
import ModulePage from "../../../src/components/ModulePage/Index"
import ServiceManager from "../../../src/components/ServiceManager/Index"
import { serviceInstallationTable } from "../../../src/components/ServiceManager/Installations"
import { confirm } from "../../../src/components/UI"
import { lazyService } from "../../../src/core/Module/LazyService"
import { ownedServiceControls } from "../../../src/core/Module/OwnedServiceControls"
import { fail, notify } from "../../../src/core/Notification"
import { modelFileKey } from "../shared/modelFile"
import type { LlamaCppSettingsV2, RuntimeObservation } from "../shared/settings"
import type { LocalModel } from "../shared/types"
import { LlamaCppT as T } from "./lang"
import { createLlamaLogs } from "./Logs"
import { createModels } from "./models/Index"
import { createRuntimeVersions } from "./runtime/Index"
import { ServiceTools, type ActiveLaunch } from "./ServiceTools"
import { createLlamaSettings } from "./settings/Index"

type ModelChoice = { key: string }
type Operations = {
  launchState: { args: Record<string, never>; result: { status: Service; current: ActiveLaunch | null } }
  observeEndpoint: { args: { generation: number }; result: RuntimeObservation }
  loadSettings: { args: Record<string, never>; result: LlamaCppSettingsV2 }
  ensureProfile: { args: ModelChoice; result: LlamaCppSettingsV2 }
  selectModel: { args: ModelChoice & { bin?: string }; result: LlamaCppSettingsV2 }
  applyLaunch: {
    args: { bin: string; modelKey: string; expectedServiceRevision: number; expectedProfileRevision: number; expectedServiceGeneration: number }
    result: { status: Service; warning?: string }
  }
}

export function createLlamaCppModule() {
  return lazyService({
    typeFlag: "llama-cpp", moduleType: "ai", asideIndex: 70,
    label: { en: "llama.cpp", zh: "llama.cpp" }, icon: "ai", asideIcon: { size: 28, contain: true },
    isService: true, asideSwitch: true, isTray: false, platforms: ["macOS"],
    capabilities: ["installations", "service", "versions", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("llama-cpp")
    const { list, provider, reloadPreferences } = serviceInstallationTable("llama-cpp", "llama.cpp", client, current, {
      switchVersion: bin => client.control("start", bin), bindRowStop: true, selectFirst: true,
    })
    provider.keepColumns = true
    provider.versionLabelOnly = true
    const controls = ownedServiceControls(list, () => list.scan(false))
    const tab = signal("service")
    const snapshot = signal<LlamaCppSettingsV2 | undefined>(undefined)
    const activeLaunch = signal<ActiveLaunch | null>(null)
    const observation = signal<RuntimeObservation | undefined>(undefined)
    const changingModel = signal(false)
    const versions = createRuntimeVersions(list.refreshAfterChange)
    const models = createModels(refreshSettings)
    const Models = models.page
    const Logs = createLlamaLogs(list.selected)
    const runtime = () => list.installations().find(item => item.bin === list.selected())
    const selectedModel = () => models.snapshot().find(item => modelFileKey(item) === snapshot()?.selectedModelKey)
    let launchGeneration = 0
    let observedStatus = ""
    let changingTab = false
    let choseTab = false

    function publish(settings: LlamaCppSettingsV2) {
      if (current() && (snapshot()?.revision ?? 0) <= settings.revision) snapshot.set(settings)
    }
    async function refreshSettings() {
      try {
        publish(await client.specific("loadSettings", {}))
        return true
      } catch (cause) {
        if (current()) fail(cause)
        return false
      }
    }
    const launchIdentity = (status: Service | null) =>
      status ? [status.generation, status.state, status.pid].join(":") : ""
    async function refreshLaunch() {
      const status = launchIdentity(list.service())
      if (!current() || !status || status === observedStatus) return
      observedStatus = status
      const request = ++launchGeneration
      const latest = () => current() && request === launchGeneration
      observation.set(undefined)
      try {
        const launch = await client.specific("launchState", {})
        if (!latest()) return
        observedStatus = launchIdentity(launch.status)
        const running = launch.status.state === "running"
        activeLaunch.set(running ? launch.current : null)
        if (!running || !launch.current) return
        const result = await client.specific("observeEndpoint", { generation: launch.status.generation })
        if (latest()) observation.set(result)
      } catch {
        if (latest()) observedStatus = ""
      }
    }
    async function refreshService() {
      const ok = await list.refreshStatus()
      if (ok) await refreshLaunch()
      return ok
    }
    async function selectServiceModel(item: LocalModel) {
      if (changingModel() || list.serviceBusy()) return false
      if (selectedModel()?.localPath === item.localPath) return true
      const status = list.service()
      const bin = status?.state === "running" ? status.bin : undefined
      const running = !!bin
      changingModel.set(true)
      try {
        if (running && !await confirm(T("switchModel"), T("confirmSwitchModel").replace("{model}", item.path))) return false
        if (!current()) return false
        const key = modelFileKey(item)
        const saved = await client.specific("ensureProfile", { key })
        if (!current()) return false
        publish(saved)
        if (bin && status) {
          const result = await client.specific("applyLaunch", {
            bin, modelKey: key, expectedServiceRevision: saved.service.revision,
            expectedProfileRevision: saved.modelProfiles[key].revision, expectedServiceGeneration: status.generation,
          })
          if (current() && result.warning) notify(undefined, result.warning, true)
        } else {
          publish(await client.specific("selectModel", { key, bin: runtime()?.bin }))
        }
        return current() && (await refreshSettings())
      } catch (cause) {
        if (current()) fail(cause)
        return false
      } finally {
        changingModel.set(false)
        if (current()) void refreshService()
      }
    }

    const settings = createLlamaSettings({
      models: models.snapshot, runtimes: list.installations, currentRuntime: runtime,
      running: list.running, serviceState: list.service, refreshModels: models.loadLocal, onApplied: refreshService,
      refreshImportedModels: models.refreshAfterMutation,
      async refreshRuntimes() {
        await reloadPreferences()
        if (!await list.refreshAfterChange()) throw new Error(T("settingsError"))
      },
      onSnapshot: publish, active: current, selectServiceModel,
      openRepository: item => { void openRepository(item) },
    })
    async function choose(id: string) {
      if (!current() || changingTab || tab() === id) return
      changingTab = true
      choseTab = true
      try {
        if (tab() === "settings" && !await settings.canLeave()) return
        if (current()) tab.set(id)
      } finally {
        changingTab = false
      }
    }
    async function openSettings(model?: LocalModel, projector?: LocalModel) {
      if (changingTab) return
      changingTab = true
      choseTab = true
      try {
        const key = model ? modelFileKey(model) : snapshot()?.selectedModelKey
        if (await settings.openModel(key, projector && modelFileKey(projector)) && current()) tab.set("settings")
      } finally {
        changingTab = false
      }
    }
    async function openRepository(item: LocalModel) {
      await choose("models")
      if (current() && tab() === "models") await models.openRepository(item)
    }

    function Tools() {
      return <ServiceTools models={models.snapshot()} selected={selectedModel()} service={snapshot()?.service}
        active={activeLaunch()} observed={observation()} running={list.running()}
        busy={changingModel() || list.serviceBusy() || ["starting", "stopping"].includes(list.service()?.state ?? "")} configure={() => void openSettings(selectedModel())}
        select={item => void selectServiceModel(item)} />
    }
    const tabs = [
      { id: "service", title: () => T("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={id => void choose(id)} tools={Tools} /> },
      { id: "versions", title: () => T("versionManager"), page: versions.page },
      { id: "models", title: () => T("models"), page: () => <Models
        configure={item => openSettings(item)} associate={item => openSettings(selectedModel(), item)} /> },
      { id: "settings", title: () => T("settings"), page: settings.page, keepMounted: true },
      { id: "logs", title: () => T("logs"), page: Logs },
    ]
    return {
      ...controls,
      page: () => <ModulePage id="llama-tabs" joined tabs={tabs} selected={tab()} onChange={id => void choose(id)} />,
      async initialize() {
        const [scanned, status] = await Promise.all([list.scan(false), refreshService(), models.loadLocal(), refreshSettings()])
        if (current() && scanned && !choseTab && !list.selected()) tab.set("versions")
        return scanned && status
      },
      tick: () => { void refreshService() },
      dirty: settings.dirty,
      canLeave: () => tab() === "settings" ? settings.canLeave() : Promise.resolve(true),
      inUse: () => controls.monitor() || models.pending() || versions.pending() || changingModel(),
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { versions.dispose(); models.dispose(); list.invalidate() },
    }
  })
}
