import { effect, openUrl, platform, signal, Text, untracked, View } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { runtimeColumns, runtimeEmpty } from "../LanguageProjects/RuntimeService"
import ServiceManager from "../ServiceManager/Index"
import { Directories, DirectoryButton } from "../ServiceManager/Directories"
import { installationTable } from "../ServiceManager/Installations"
import type { AliasInterpreters } from "../ServiceManager/AliasInterpreter"
import { RowButton } from "../ServiceManager/RowButton"
import type { TerminalSessions } from "../Terminal/Sessions"
import { Header, IconButton, panel, Segments } from "../UI"
import { CatalogOperations } from "./CatalogOperations"
import { managedArchiveSource } from "./ManagedArchiveSource"
import { ManagerContent } from "./ManagerContent"
import { PackageSources, type Manager } from "./PackageSources"
import { StaticTable } from "./StaticTable"

import type { ExtraSource } from "./Provider"
type Definition = {
  typeFlag: string
  label: string
  homepage: string
  managers?: readonly Manager[]
  static?: boolean
  interpreters?: AliasInterpreters
  runtime?: boolean
  localEmpty?: (loading: boolean) => string
  executable?: string
  portPresenceOnly?: boolean
  sdkman?: (refreshInstalled: () => Promise<boolean>) => ExtraSource
}

// VersionManager/all.vue keeps Local and online sources in the same header.
// The tab owns its source and pending work even when a sibling page replaces it.
export function combinedVersions(def: Definition, sessions: TerminalSessions, current: () => boolean) {
  const key = def.typeFlag
  const client = new ModuleClient(key)
  const table = installationTable(key, def.label, client, current, { catalogSelection: def.runtime, versioned: def.runtime && platform.os === "macos", showHidden: def.runtime })
  const { list, provider } = table
  provider.highlightEnvironment = true
  provider.versionLabelOnly = true
  if (def.runtime) runtimeColumns(provider, true)
  const active = signal("local")
  const sdkman = def.sdkman?.(list.refreshAfterChange)
  const sdkKey = key + "-sdkman"
  const archive = def.static ? managedArchiveSource(key, def.label, client, table, {
    executable: def.executable,
    localRemoval: def.runtime && platform.os === "macos" ? client.removalIdentity : undefined,
    refreshOnTransferEnd: def.runtime && platform.os === "macos",
  }) : undefined
  const catalogs = new PackageSources(platform.os, !!archive, client, def.managers)
  const operations = new CatalogOperations(sessions, catalogs, {
    module: key, label: def.label, installed: list.refreshAfterChange, portPresenceOnly: def.portPresenceOnly,
    inlineBrew: !!def.runtime && platform.os === "macos",
    brewInstalled: def.runtime && platform.os === "macos" ? table.refreshPreservingPreferences : undefined,
  })
  let loaded = false
  const scan = async (force: boolean) => {
    loaded = await list.scan(force)
    return loaded
  }
  const page = () => {
    const directories = signal(false)
    const source = () => catalogs.options.find(value => active() === value)
    const manager = () => {
      const value = source()
      return value === "static" ? undefined : value
    }
    const fetching = () => active() === sdkKey ? !!sdkman?.loading() : active() === "local" ? list.fetching() :
      active() === "static" ? !!archive?.source.loading() :
      !!manager() && catalogs[manager()!].fetching()
    const blocked = () => {
      const source = manager()
      if (!source) return fetching()
      return catalogs[source].loading() ||
        (source === "brew" ? operations.updates.installingBrew() : operations.portBusy())
    }
    const refresh = () => {
      if (active() === sdkKey) void sdkman?.refresh()
      else if (active() === "local") void scan(true)
      else if (active() === "static") void archive?.source.refresh()
      else if (manager()) void catalogs.load(manager()!, true)
    }
    effect(() => {
      const value = active()
      return untracked(() => {
        if (value === "local") {
          // A successful empty Rust snapshot is cached too. Recheck it only on re-entry.
          if (!list.fetching() && (!loaded || !list.installations().length)) void scan(loaded)
        } else if (value === "static") return archive?.source.enter()
        else if (value === "brew") operations.loadBrew()
        else if (value === "port") void catalogs.load("port")
      })
    })
    const titles = { static: "Static", brew: "Homebrew", port: "MacPorts" }
    const Removal = archive?.removal.view
    return <View class={panel}>
      <Header right={
        <RowButton id={active() === sdkKey ? "sdkman-" + key + "-refresh" : active() === "local" ? "service-refresh" : "catalog-refresh"}
          size={24} spinning={fetching()} disabled={blocked()} name="icon_refresh" label={t("refresh")} onPress={refresh} />
      }>
        <View class="flex-row items-center">
          <Text class="text-sm text-foreground">{def.label}</Text>
          <DirectoryButton compact open={() => directories.set(true)} />
          <View class="ml-2">
            <IconButton id="version-homepage" name="http" size={20} toolWidth={32} label={def.homepage}
              onPress={() => void openUrl(def.homepage).catch(fail)} />
          </View>
        </View>
        <View class="ml-3 shrink">
          <Segments id={key + "-source"} joined="small" itemHeight={22} onCard value={active()} onChange={active.set}
            items={[
              { value: "local", title: t("local") },
              ...catalogs.options.map(value => ({ value, title: titles[value] })),
              ...(sdkman ? [{ value: sdkKey, title: "SDKMAN" }] : []),
            ]} />
        </View>
      </Header>
      <If when={active() === "local"}>
        <ServiceManager provider={provider} embedded interpreters={def.interpreters}
          emptyWhileFetching={!!def.localEmpty}
          emptyState={def.runtime ? () => runtimeEmpty(def.localEmpty?.(list.fetching())) : undefined} />
      </If>
      <If when={active() === "static" && !!archive}><StaticTable source={archive!.source} insetLibrary={def.runtime && platform.os === "macos"} /></If>
      <If when={manager() === "brew"}>
        <ManagerContent manager="brew" catalog={catalogs.brew} operations={operations} />
      </If>
      <If when={manager() === "port"}>
        <ManagerContent manager="port" catalog={catalogs.port} operations={operations} />
      </If>
      <If when={active() === sdkKey && !!sdkman}>{sdkman?.page()}</If>
      <If when={directories()}><Directories provider={provider.directories!} close={() => directories.set(false)} /></If>
      {Removal ? <Removal /> : null}
    </View>
  }
  return {
    tabs: [{id: key, title: () => def.label, page}],
    pending: () => operations.pending() || sessions.owns(key) || !!sdkman?.pending() ||
      !!archive?.source.active() || !!archive?.source.busy(),
    refreshInstalled: () => {
      if (loaded || list.fetching()) void list.refreshAfterChange()
    },
    dispose: () => {
      sdkman?.dispose()
      if (def.runtime) archive?.removal.close()
      archive?.source.dispose()
      operations.dispose()
      catalogs.dispose()
      list.invalidate()
    },
  }
}
