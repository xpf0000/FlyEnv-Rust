import { signal } from "nsh"
import type { Installation, Version } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { serviceInstallationTable } from "../ServiceManager/Installations"
import { managedArchiveSource } from "./ManagedArchiveSource"
import type { StaticSource, StaticVersion, Transfer } from "./Provider"
import { StaticController } from "../../core/Module/ModuleStaticItem"
import { fail } from "../../core/Notification"

import type { Operations } from "./TransferWire"
import type { StaticOperations } from "../../core/Module/ModuleStaticItem"

type Client = ModuleClient<Installation, Pick<Operations, "transfers" | "cancelTransfer">>
type Table = ReturnType<typeof serviceInstallationTable>

// One snapshot per tick, regardless of the number of active rows. Only the
// listener present when the request began may consume its reply after a retry.
function progress(client: Client, report: StaticOperations["fail"]) {
  const listeners = new Map<string, (event: Transfer) => void>()
  let timer: ReturnType<typeof setTimeout> | undefined
  let pending = false
  let reported = false
  function schedule() {
    if (timer === undefined && !pending && listeners.size) timer = setTimeout(poll, 250)
  }
  async function poll() {
    timer = undefined
    pending = true
    const requested = new Map(listeners)
    try {
      const snapshots = await client.specific("transfers", {})
      reported = false
      for (const snapshot of snapshots) {
        const receive = requested.get(snapshot.version)
        if (receive && listeners.get(snapshot.version) === receive) receive(snapshot)
      }
    } catch (error) {
      if (!reported && listeners.size) report(error)
      reported = true
    } finally {
      pending = false
      schedule()
    }
  }
  return (version: string, receive: (event: Transfer) => void) => {
    listeners.set(version, receive)
    schedule()
    return () => {
      if (listeners.get(version) === receive) listeners.delete(version)
      if (!listeners.size && timer !== undefined) {
        clearTimeout(timer)
        timer = undefined
      }
    }
  }
}

// The per-version transfer identity survives navigation. Each provider still
// supplies its own product label, directory layout and executable policy.
export function parallelArchiveSource(client: Client, table: Table, options: {
  module: string
  label: string
  refreshCatalog?(): Promise<Version[]>
  query?: { clear: boolean; emptyOnError(error: unknown): boolean }
  localReleases?(): Promise<Version[]>
  name?(version: string): string
  executable?: string
  current?(): boolean
  localRemoval?: ModuleClient["removalIdentity"]
  onError?: StaticOperations["fail"]
  refreshOnTransferEnd?: boolean
  matches?(directory: string, bin: string, version: string): boolean
}) {
  let disposed = false
  const { source: catalog, removal, operations } = managedArchiveSource(options.module, options.label, client, table, {
    current: () => !disposed && (options.current?.() ?? true),
    executable: options.executable, localRemoval: options.localRemoval, onError: options.onError,
    refreshOnTransferEnd: options.refreshOnTransferEnd,
    matches: options.matches,
  })
  const watch = progress(client, options.onError ?? fail)
  const rows = signal(new Map<string, StaticController>())
  const active = () => Array.from(rows().values()).find(row => row.active())

  function controller({ version }: StaticVersion) {
    const previous = rows().get(version)
    if (previous) return previous
    const row: StaticController = new StaticController({
      ...operations,
      watch: receive => watch(version, receive),
      cancel: () => client.specific("cancelTransfer", { version }),
      // StaticController refreshes after a successful install. A catalog
      // already in flight may have sampled the filesystem before publication.
      catalog: async () => {
        if (catalog.loading()) await catalog.refresh()
        if (disposed) return []
        if (row.transfer()?.state === "installed") {
          catalog.catalog.update(items => items.map(item => item.version === version
            ? { ...item, installed: true, managed: true } : item))
        }
        if (!await catalog.refresh()) throw new Error(catalog.error())
        return catalog.catalog()
      },
    })
    rows.set(new Map(rows()).set(version, row))
    return row
  }

  const idle = { transfer: () => null, busy: () => false, active: () => false, cancel: async () => {} }
  // Only list entry and the refresh button use the renderer query policy.
  // Transfers, publication checks and local reconciliation keep their own
  // error and completion paths.
  const query = (load: StaticOperations["catalog"] = operations.catalog) => {
    const policy = options.query
    if (!policy || disposed || catalog.loading()) return catalog.refresh(load)
    if (policy.clear) catalog.catalog.set([])
    return catalog.refresh(async () => {
      try {
        return await load()
      } catch (error) {
        if (!policy.emptyOnError(error)) throw error
        console.error("Version list unavailable", error)
        return []
      }
    })
  }
  const source: StaticSource & { dispose(): void } = {
    catalog: options.name ? () => catalog.catalog().map(item => ({ ...item, name: options.name!(item.version) })) : catalog.catalog,
    loading: catalog.loading,
    error: catalog.error,
    enter: () => {
      // No global watchTransfer: it can only describe one transfer at a time.
      if (operations.refreshOnEnter || !catalog.catalog().length) void query()
      return () => {}
    },
    refresh: () => query(options.refreshCatalog),
    forRow: item => {
      const row = rows().get(item.version)
      const task = row?.transfer()
      if (task?.url && (task.url !== item.url || task.occurrence !== item.occurrence)) return idle
      return row ?? idle
    },
    active: () => !!active(),
    busy: () => catalog.busy() || Array.from(rows().values()).some(row => row.busy()),
    transfer: () => active()?.transfer() ?? null,
    cancel: async () => { await active()?.cancel() },
    download: async item => {
      if (!disposed && !catalog.busy()) await controller(item).download(item)
    },
    uninstall: async item => {
      const row = rows().get(item.version)
      if (disposed || row?.active() || row?.busy()) return
      await catalog.uninstall(item)
    },
    dispose: () => {
      disposed = true
      catalog.dispose()
      for (const row of rows().values()) row.dispose()
    },
  }
  let scan = 0
  async function syncInstalled() {
    const pending = ++scan
    const read = options.localReleases
    if (!read || disposed) return
    const reconcile = async () => {
      if (disposed || pending !== scan) return
      const initial = catalog.catalog()
      if (!initial.length) return
      try {
        const observed = await read()
        if (disposed || pending !== scan || initial !== catalog.catalog()) return
        const current = new Map(observed.map(row => [row.version, row]))
        catalog.catalog.set(initial.map(item => {
          const row = current.get(item.version)
          return row?.url === item.url ? { ...item, ...row, removalIdentity: row.removalIdentity } : item
        }))
      } catch (error) {
        // A supplementary file check cannot invalidate a successful scan.
        if (!disposed && pending === scan) console.error("Static installation check failed", error)
      }
    }
    // Join an existing feed request without making service discovery wait for
    // the network. Otherwise update local flags before publishing selection.
    if (catalog.loading()) void catalog.refresh().then(ok => ok ? reconcile() : undefined)
    else await reconcile()
  }
  return { source, removal, syncInstalled }
}
