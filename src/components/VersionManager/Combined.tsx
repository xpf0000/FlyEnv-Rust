import { effect, openUrl, platform, signal, Text, untracked, View, type JSX } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import ServiceManager from "../ServiceManager/Index"
import { Directories } from "../ServiceManager/Directories"
import { installationTable } from "../ServiceManager/Installations"
import type { AliasInterpreters } from "../ServiceManager/AliasInterpreter"
import { RowButton } from "../ServiceManager/RowButton"
import type { TerminalSessions } from "../Terminal/Sessions"
import { Header, IconButton, panel, Segments } from "../UI"
import { CatalogOperations } from "./CatalogOperations"
import { managedArchiveSource } from "./ManagedArchiveSource"
import { ManagerTable } from "./ManagerTable"
import { PackageSources, type Manager } from "./PackageSources"
import { StaticTable } from "./StaticTable"

registerMessages("combined", {
  directory: ["Customize the version path, it will automatically find the executable file in the bin&sbin directory of this path.",
    "自定义版本路径，会自动在此路径的 bin&sbin 目录下查找可执行文件"],
})

type ExtraSource = { page: () => JSX.Element; pending: () => boolean; dispose: () => void }
type Definition = {
  typeFlag: string
  label: string
  homepage: string
  managers?: readonly Manager[]
  static?: boolean
  interpreters?: AliasInterpreters
  selectable?: boolean
  sdkman?: (refreshInstalled: () => Promise<boolean>) => ExtraSource
}

// VersionManager/all.vue keeps Local and online sources in the same header.
// The tab owns its source and pending work even when a sibling page replaces it.
export function combinedVersions(def: Definition, sessions: TerminalSessions, current: () => boolean) {
  const key = def.typeFlag
  const client = new ModuleClient(key)
  const table = installationTable(key, def.label, client, current)
  const { list, provider } = table
  provider.highlightEnvironment = true
  provider.versionLabelOnly = !def.selectable
  const active = signal("local")
  const sdkman = def.sdkman?.(list.refreshAfterChange)
  const sdkKey = key + "-sdkman"
  const archive = def.static ? managedArchiveSource(key, def.label, client, table) : undefined
  const catalogs = new PackageSources(platform.os, !!archive, client, def.managers)
  const operations = new CatalogOperations(sessions, catalogs, {
    module: key, label: def.label, installed: list.refreshAfterChange,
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
    const fetching = () => active() === "local" ? list.fetching() :
      active() === "static" ? !!archive?.source.loading() :
      !!manager() && (catalogs[manager()!].loading() || sessions.known().some(s =>
        !s.completed && s.target.key.startsWith(manager() + ":")))
    const refresh = () => {
      if (active() === "local") void scan(true)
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
        else if (manager()) void catalogs.load(manager()!)
      })
    })
    const titles = { static: "Static", brew: "Homebrew", port: "MacPorts" }
    const Removal = archive?.removal.view
    return <View class={panel}>
      <Header right={<If when={active() !== sdkKey}>
        <RowButton id={active() === "local" ? "service-refresh" : "catalog-refresh"}
          size={24} spinning={fetching()} disabled={fetching()} name="icon_refresh" label={t("refresh")} onPress={refresh} />
      </If>}>
        <View class="flex-row items-center">
          <Text class="text-sm text-foreground">{def.label}</Text>
          <IconButton id="service-directories" name="folder-add" size={14} toolWidth={21} label={t("combined.directory")}
            onPress={() => directories.set(true)} />
          <IconButton id="version-homepage" name="http" size={20} toolWidth={36} label={def.homepage}
            onPress={() => void openUrl(def.homepage).catch(fail)} />
        </View>
        <View class="ml-[15px] shrink">
          <Segments id={key + "-source"} joined="small" value={active()} onChange={active.set}
            items={[
              { value: "local", title: t("local") },
              ...catalogs.options.map(value => ({ value, title: titles[value] })),
              ...(sdkman ? [{ value: sdkKey, title: "SDKMAN" }] : []),
            ]} />
        </View>
      </Header>
      <If when={active() === "local"}>
        <ServiceManager provider={provider} embedded interpreters={def.interpreters} />
      </If>
      <If when={active() === "static" && !!archive}><StaticTable source={archive!.source} /></If>
      <If when={!!manager()}>
        <ManagerTable manager={manager()!} catalog={catalogs[manager()!]} operations={operations} />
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
      archive?.source.dispose()
      operations.dispose()
      catalogs.dispose()
      list.invalidate()
    },
  }
}
