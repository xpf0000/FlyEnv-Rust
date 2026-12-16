import { signal } from "nsh"
import type { Download, Installation, Version } from "../bridge"
import type { ModuleClient } from "../bridge/ModuleClient"
import type { serviceInstallationTable } from "../components/ServiceManager/Installations"
import { managedArchiveSource } from "../components/VersionManager/ManagedArchiveSource"
import type { StaticSource, StaticVersion, Transfer } from "../components/VersionManager/Provider"
import { StaticController } from "../core/Module/ModuleStaticItem"
import { fail } from "../core/Notification"

type Operations = {
  transfers: { args: Record<string, never>; result: Download[] }
  cancelTransfer: { args: { version: string }; result: Download }
}
type Client = ModuleClient<Installation, Operations>
type Table = ReturnType<typeof serviceInstallationTable>

// One snapshot per tick, regardless of the number of active rows. Only the
// listener present when the request began may consume its reply after a retry.
function progress(client: Client) {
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
      if (!reported && listeners.size) fail(error)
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

// The per-version transfer identity survives navigation. Each plugin still
// supplies its own product label, directory layout and executable policy.
export function parallelArchiveSource(client: Client, table: Table, options: {
  module: string
  label: string
  refreshCatalog?(): Promise<Version[]>
  name(version: string): string
  matches(directory: string, bin: string, version: string): boolean
}) {
  let disposed = false
  const { source: catalog, removal, operations } = managedArchiveSource(options.module, options.label, client, table, {
    current: () => !disposed,
    matches: options.matches,
  })
  const watch = progress(client)
  const rows = signal(new Map<string, StaticController>())
  const active = () => Array.from(rows().values()).find(row => row.active())

  function controller({ version }: StaticVersion) {
    const previous = rows().get(version)
    if (previous) return previous
    const row = new StaticController({
      ...operations,
      watch: receive => watch(version, receive),
      cancel: () => client.specific("cancelTransfer", { version }),
      // StaticController refreshes after a successful install. A catalog
      // already in flight may have sampled the filesystem before publication.
      catalog: async () => {
        if (catalog.loading()) await catalog.refresh()
        if (disposed) return []
        catalog.catalog.update(items => items.map(item => item.version === version
          ? { ...item, installed: true, managed: true } : item))
        if (!await catalog.refresh()) throw new Error(catalog.error())
        return catalog.catalog()
      },
    })
    rows.set(new Map(rows()).set(version, row))
    return row
  }

  const idle = { transfer: () => null, busy: () => false, active: () => false, cancel: async () => {} }
  const source: StaticSource & { dispose(): void } = {
    catalog: () => catalog.catalog().map(item => ({ ...item, name: options.name(item.version) })),
    loading: catalog.loading,
    error: catalog.error,
    enter: () => {
      // No global watchTransfer: it can only describe one transfer at a time.
      void catalog.refresh()
      return () => {}
    },
    refresh: () => catalog.refresh(options.refreshCatalog),
    forRow: item => rows().get(item.version) ?? idle,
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
  return { source, removal }
}
