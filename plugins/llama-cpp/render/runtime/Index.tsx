// FlyEnv c39c72d plugins/llamacpp/render/runtime/Index.vue.
import { cleanup, signal, View } from "nsh"
import type { Download, Installation } from "../../../../src/bridge"
import { ModuleClient } from "../../../../src/bridge/ModuleClient"
import { StaticTable } from "../../../../src/components/VersionManager/StaticTable"
import type { StaticSource, StaticVersion } from "../../../../src/components/VersionManager/Provider"
import { confirm, Header, panel, Segments } from "../../../../src/components/UI"
import { RowButton } from "../../../../src/components/ServiceManager/RowButton"
import { StaticController, type StaticOperations, type Transfer } from "../../../../src/core/Module/ModuleStaticItem"
import { fail, notify } from "../../../../src/core/Notification"
import { t } from "../../../../src/lang"
import { LlamaCppT as T } from "../lang"

import type { Channel, Operations as CatalogOperations, Release } from "../Wire"
type TransferQuery = { version: string }
type Operations = CatalogOperations & {
  runtimeInstall: { args: TransferQuery & { channel: Channel }; result: Download }
  runtimeProgress: { args: TransferQuery; result: Download }
  runtimeCancel: { args: TransferQuery; result: Download }
}

function releaseName(release: Release) {
  if (!release.size) return "llama.cpp · metal"
  const units = ["Bytes", "KB", "MB", "GB"]
  const unit = Math.max(0, Math.min(units.length - 1, Math.floor(Math.log2(release.size) / 10)))
  const amount = Number((release.size / 1024 ** unit).toFixed(2))
  return "llama.cpp · metal · " + amount + " " + units[unit]
}

function watchProgress(client: ModuleClient<Installation, Operations>, version: string,
  receive: (value: Transfer) => void) {
  let active = true
  let reported = false
  let timer: ReturnType<typeof setTimeout>
  const poll = async () => {
    try {
      const value = await client.specific("runtimeProgress", { version })
      if (active) receive(value)
      reported = false
    } catch (error) {
      if (active && !reported) fail(error)
      reported = true
    } finally {
      if (active) timer = setTimeout(poll, 250)
    }
  }
  timer = setTimeout(poll, 250)
  return () => {
    active = false
    clearTimeout(timer)
  }
}

export function createRuntimeVersions(refreshInstalled: () => Promise<boolean>) {
  const client = new ModuleClient<Installation, Operations>("llama-cpp")
  const channel = signal<Channel>("stable")
  const rows = signal(new Map<string, { release: StaticVersion; owner: StaticController }>())
  let disposed = false
  let requestedChannel: Channel = "stable"
  const releaseWarning = signal("")
  const listedChannel = signal<Channel>("stable")
  const fetchRows = async (refresh: boolean): Promise<StaticVersion[]> => {
    const selected = requestedChannel = channel()
    const result = await client.specific("runtimeCatalog", { channel: selected, refresh })
    listedChannel.set(selected)
    releaseWarning.set(result.warning ?? "")
    return result.rows.map(release => ({
      ...release, name: releaseName(release),
      displayVersion: release.promotedAs ? release.promotedAs + " · " + release.version : undefined,
    }))
  }

  const operations: StaticOperations = {
    catalog: () => fetchRows(false),
    watch: () => () => {},
    download: ({ version }) => client.specific("runtimeInstall", { version, channel: channel() }),
    cancel: client.cancel,
    confirmUninstall: async (_version, identity) => {
      if (!identity) throw new Error(t("versionDelete.changed"))
      return confirm(T("remove"), T("confirmRemoveRuntime"))
    },
    uninstall: (request) => client.uninstall(request),
    refreshInstalled,
    installedWarning: message => notify("installed", message),
    partial: version => notify("refreshIncomplete", undefined, true, { version }),
    fail,
  }
  const listing = new StaticController(operations)
  const ownerFor = (release: StaticVersion) => {
    const { version } = release
    const prior = rows().get(version)
    if (prior) {
      rows.set(new Map(rows()).set(version, { release, owner: prior.owner }))
      return prior.owner
    }
    const owner = new StaticController({
      ...operations,
      watch: receive => watchProgress(client, version, receive),
      cancel: () => client.specific("runtimeCancel", { version }),
      catalog: async () => {
        // A pending inventory request may have read the prior filesystem state.
        if (listing.loading()) await listing.refresh()
        if (!await listing.refresh()) throw new Error(listing.error())
        return listing.catalog()
      },
    })
    rows.set(new Map(rows()).set(version, { release, owner }))
    return owner
  }
  const busyRows = () => Array.from(rows().values()).some(({ owner }) => owner.active() || owner.busy())
  const idle = { transfer: () => null, active: () => false, busy: () => false, cancel: async () => {} }
  const source: StaticSource = {
    catalog: () => {
      const listed = listing.catalog()
      const switching = listedChannel() !== channel()
      const visible = switching ? listed.map(row => row.installed ? row : { ...row, disabled: true }) : listed
      const present = new Set(visible.map(row => row.version))
      // The running transfer keeps its control during an offline refresh or
      // a channel change. Retired downloads and removed rows drop away.
      const active = [...rows().values()].filter(({ release, owner }) =>
        !release.installed && !present.has(release.version) && (owner.active() || owner.busy()))
      return [...visible, ...active.map(({ release }) => ({ ...release, disabled: true }))]
    },
    loading: listing.loading,
    error: () => listing.error() || releaseWarning(),
    enter: () => {
      const selected = channel()
      const older = listing.loading() && requestedChannel !== selected
      let mounted = true
      void listing.refresh().then(() => {
        if (older && mounted && !disposed && channel() === selected && listedChannel() !== selected)
          void listing.refresh()
      })
      return () => { mounted = false }
    },
    refresh: () => listing.refresh(() => fetchRows(true)),
    forRow: item => rows().get(item.version)?.owner ?? idle,
    ...idle,
    download: async item => {
      if (!disposed && !source.loading() && listedChannel() === channel()) await ownerFor(item).download(item)
    },
    uninstall: async item => {
      if (!disposed) await ownerFor(item).uninstall(item)
    },
  }
  const choose = (value: string) => {
    if ((value !== "stable" && value !== "prerelease") || channel() === value || listing.loading()) return
    channel.set(value)
    void listing.refresh()
  }
  const RuntimePage = () => {
    channel.set("stable")
    cleanup(source.enter())
    return <View class={panel}>
      <Header label="llama.cpp" right={
        <RowButton id="catalog-refresh" size={24} label={T("refresh")} name="icon_refresh"
          disabled={source.loading()} spinning={source.loading()} onPress={() => void source.refresh()} />
      }>
        <View class="ml-6 shrink">
          <Segments id="llama-runtime-channel" joined="small" onCard value={channel()} onChange={choose}
            items={[
              { value: "stable", title: T("stable"), disabled: source.loading() },
              { value: "prerelease", title: T("prerelease"), disabled: source.loading() },
            ]} />
        </View>
      </Header>
      <StaticTable source={source} />
    </View>
  }
  return {
    page: RuntimePage,
    pending: busyRows,
    dispose() {
      disposed = true
      listing.dispose()
      for (const { owner } of rows().values()) owner.dispose()
    },
  }
}
