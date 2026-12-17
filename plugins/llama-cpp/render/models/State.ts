// FlyEnv c39c72d plugins/llamacpp/render/controller.ts modelView, scanLocalModels,
// downloadModel and deleteModel. Lifetime belongs to the admitted plugin.
import { computed, signal } from "nsh"
import type { Download, Installation } from "../../../../src/bridge"
import { ModuleClient } from "../../../../src/bridge/ModuleClient"
import { fail, notify } from "../../../../src/core/Notification"
import type { ModelMemory } from "../../../../src/core/ModelSize"
import { modelFileKey } from "../../shared/modelFile"
import type { HubModel, HubModelFile, LocalModel } from "../../shared/types"
import { LlamaCppT as T } from "../lang"

type LocalSnapshot = { models: LocalModel[]; files: LocalModel[]; status: string; skipped: string[] }
type Query = { query: string; page: number; refresh: boolean; proxy?: string }
type Tree = { repoId: string; revision: string; refresh: boolean; proxy?: string }
type Selection = Pick<HubModelFile, "repoId" | "revision" | "path">
type Id = { operation: string }
type Empty = Record<never, never>

type Operations = {
  hardware: { args: Record<string, never>; result: ModelMemory }
  localModels: { args: Empty; result: LocalSnapshot }
  revealModel: { args: { localPath: string }; result: boolean }
  deleteModel: { args: { model: LocalModel }; result: { warning?: string } }
  hubSearch: { args: Query; result: HubModel[] }
  hubFiles: { args: Tree; result: HubModelFile[] }
  downloadModel: { args: Id & { selection: Selection; proxy?: string }; result: Download }
  modelProgress: { args: Empty; result: Download }
  cancelModel: { args: Id; result: Download }
  modelDownloadRecord: { args: Id; result: LocalModel | null }
  retryModelRegistration: { args: Id; result: LocalModel }
}

type Active = {
  id: string
  target: HubModelFile
  status: "starting" | "running" | "cancelling" | "partial"
  progress?: Download
  error?: string
}
type Files = { items?: HubModelFile[]; error?: string; loading: boolean }

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

export function createModelState(refresh?: () => Promise<unknown>, proxy?: () => string | undefined) {
  const client = new ModuleClient<Installation, Operations>("llama-cpp")
  const activeTab = signal("local")
  const query = signal("")
  const results = signal<HubModel[]>([])
  const expanded = signal(new Set<string>())
  const files = signal(new Map<string, Files>())
  const snapshot = signal<LocalModel[]>([])
  const page = signal(0)
  const searching = signal(false)
  const checking = signal(false)
  const scanWarning = signal("")
  const operation = signal<Active | undefined>()
  const mutating = signal(false)
  const hardware = signal<ModelMemory>()
  const busy = computed(() => mutating() || !!operation())
  const downloaded = computed(() =>
    new Map(snapshot().map(model => [modelFileKey(model), model])))
  let disposed = false
  let preload = false
  let hardwarePending = false
  let epoch = 0
  let treeEpoch = 0
  let searchFlight: { key: string; work: Promise<void> } | undefined
  let localFlight: Promise<LocalModel[]> | undefined
  let progressTimer: ReturnType<typeof setTimeout> | undefined

  function loadLocal(): Promise<LocalModel[]> {
    if (disposed) return Promise.resolve(snapshot())
    if (localFlight) return localFlight
    checking.set(true)
    const work = client.specific("localModels", {}).then(result => {
      if (!disposed) {
        snapshot.set(result.models)
        scanWarning.set(result.skipped.join("\n"))
      }
      return result.models
    }).catch((error: unknown) => {
      if (!disposed) scanWarning.set(message(error))
      return snapshot()
    }).finally(() => {
      if (localFlight === work) {
        localFlight = undefined
        if (!disposed) checking.set(false)
      }
    })
    localFlight = work
    return work
  }

  async function refreshAfterMutation() {
    // A pending scan may have sampled the preceding state. Always request
    // one new snapshot after publication or successful deletion.
    if (localFlight) await localFlight
    if (disposed) return
    await loadLocal()
    if (!disposed) {
      try { await refresh?.() }
      catch (error) { if (!disposed) fail(error) }
    }
  }

  function search(index = 0, refreshCatalog = false): Promise<void> {
    if (disposed) return Promise.resolve()
    const value = query().trim()
    const proxyUrl = proxy?.()
    const key = JSON.stringify([value, index, refreshCatalog, proxyUrl])
    if (searchFlight?.key === key) return searchFlight.work
    const generation = ++epoch
    searching.set(true)
    const work = client.specific("hubSearch", { query: value, page: index, refresh: refreshCatalog, proxy: proxyUrl })
      .then(rows => {
        if (disposed || generation !== epoch) return
        results.set(rows)
        page.set(index)
        expanded.set(new Set())
        files.set(new Map())
        treeEpoch++
        preload = true
      })
      .catch((error: unknown) => {
        if (!disposed && generation === epoch) fail(error)
      })
      .finally(() => {
        if (generation === epoch) {
          searchFlight = undefined
          if (!disposed) searching.set(false)
        }
      })
    searchFlight = { key, work }
    return work
  }

  async function loadFiles(id: string) {
    if (disposed) return
    const current = files().get(id)
    if (current?.loading || current?.items) return
    const model = results().find(row => row.id === id)
    if (!model) return
    const generation = treeEpoch
    files.update(rows => new Map(rows).set(id, { loading: true }))
    try {
      const rows = await client.specific("hubFiles", {
        repoId: id, revision: "main", refresh: false, proxy: proxy?.(),
      })
      if (!disposed && generation === treeEpoch) {
        const items = rows.map(row => ({ ...row, license: model.license ?? row.license }))
        files.update(prior => new Map(prior).set(id, { loading: false, items }))
      }
    } catch (error) {
      if (!disposed && generation === treeEpoch) {
        files.update(prior => new Map(prior).set(id, { loading: false, error: message(error) }))
        fail(error)
      }
    }
  }

  function toggle(id: string) {
    const next = new Set(expanded())
    if (next.delete(id)) {
      expanded.set(next)
      return
    }
    next.add(id)
    expanded.set(next)
    void loadFiles(id)
  }

  async function enter() {
    if (disposed) return
    if (!hardware() && !hardwarePending) {
      hardwarePending = true
      void client.specific("hardware", {}).then(value => {
        if (!disposed) hardware.set(value)
      }).catch(() => {}).finally(() => { hardwarePending = false })
    }
    await loadLocal()
    if (!disposed && !preload) await (searchFlight?.work ?? search(0))
  }

  function choose(tab: string) {
    if (tab !== "local" && tab !== "library" || tab === activeTab()) return
    activeTab.set(tab)
    if (tab === "library" && !preload && !searchFlight) void search(0)
  }

  function matches(id: string) {
    return !disposed && id === operation()?.id
  }

  async function consume(id: string, progress: Download) {
    if (!matches(id)) return
    const current = operation()!
    if (progress.version !== id) return
    if (progress.state === "installed") {
      // The file is committed before its separate catalogue write. The
      // receipt stays usable, and recovery only retries that write.
      const model = await client.specific("modelDownloadRecord", { operation: id }).catch(error => {
        if (matches(id)) fail(error)
        return null
      })
      if (!matches(id)) return
      if (model) snapshot.update(rows => [...rows.filter(row => row.localPath !== model.localPath), model])
      if (progress.warning) {
        operation.set({ ...operation()!, status: "partial", progress, error: progress.warning })
        return
      }
      await refreshAfterMutation()
      if (!matches(id)) return
      operation.set(undefined)
      notify("success")
    } else if (progress.state === "error" || progress.state === "cancelled") {
      operation.set(undefined)
      if (progress.state === "error") fail(new Error(progress.error ?? T("downloadStatus")))
    } else if (current.status !== "cancelling" && current.status !== "partial") {
      operation.set({ ...current, status: "running", progress })
    }
  }

  function watch(id: string) {
    let reported = false
    const poll = async () => {
      if (!matches(id) || operation()?.status === "partial") return
      try {
        const state = await client.specific("modelProgress", {})
        await consume(id, state)
        reported = false
      } catch (error) {
        if (matches(id) && !reported) fail(error)
        reported = true
      } finally {
        if (matches(id) && operation()?.status !== "partial")
          progressTimer = setTimeout(() => void poll(), 220)
      }
    }
    progressTimer = setTimeout(() => void poll(), 220)
  }

  async function download(target: HubModelFile) {
    if (disposed || busy()) return
    const id = crypto.randomUUID()
    operation.set({ id, target: { ...target }, status: "starting" })
    try {
      const { repoId, revision, path } = target
      await client.specific("downloadModel", { operation: id, selection: { repoId, revision, path }, proxy: proxy?.() })
      if (matches(id)) {
        if (operation()?.status === "starting") operation.set({ ...operation()!, status: "running" })
        watch(id)
      }
    } catch (error) {
      if (matches(id)) {
        operation.set(undefined)
        fail(error)
      }
    }
  }

  async function cancel() {
    const prior = operation()
    if (!prior || prior.status !== "running" || !matches(prior.id)) return
    operation.set({ ...prior, status: "cancelling" })
    try {
      await client.specific("cancelModel", { operation: prior.id })
    } catch (error) {
      if (matches(prior.id) && operation()?.status === "cancelling") {
        operation.set(prior)
        fail(error)
      }
    }
  }

  async function retryRegistration() {
    const prior = operation()
    if (disposed || mutating() || prior?.status !== "partial") return
    mutating.set(true)
    try {
      const model = await client.specific("retryModelRegistration", { operation: prior.id })
      if (!matches(prior.id)) return
      snapshot.update(rows => [...rows.filter(row => row.localPath !== model.localPath), model])
      await refreshAfterMutation()
      if (!matches(prior.id)) return
      operation.set(undefined)
      notify("success")
    } catch (error) {
      if (matches(prior.id)) {
        operation.set({ ...prior, error: message(error) })
        fail(error)
      }
    } finally {
      if (!disposed) mutating.set(false)
    }
  }

  async function remove(model: LocalModel) {
    if (disposed || busy()) return
    mutating.set(true)
    try {
      const result = await client.specific("deleteModel", { model })
      if (!disposed) snapshot.update(rows => rows.filter(row => row.localPath !== model.localPath))
      await refreshAfterMutation()
      if (!disposed) {
        if (result.warning) notify(undefined, result.warning, true)
        else notify("success")
      }
    } catch (error) {
      if (!disposed) fail(error)
    } finally {
      if (!disposed) mutating.set(false)
    }
  }

  return {
    activeTab, query, results, page, expanded, files, snapshot, downloaded,
    checking, searching, scanWarning, operation, hardware, pending: busy, mutating,
    loadLocal, refreshAfterMutation, search, enter, choose, toggle, loadFiles, download, remove, cancel,
    retryRegistration,
    reveal: (model: LocalModel) => client.specific("revealModel", { localPath: model.localPath })
      .catch(error => { if (!disposed) fail(error) }),
    dispose() {
      disposed = true
      epoch++
      treeEpoch++
      clearTimeout(progressTimer)
    },
  }
}

export type ModelState = ReturnType<typeof createModelState>
