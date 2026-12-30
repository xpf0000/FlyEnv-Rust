import { DocumentColors, iniColors } from "../Log/DocumentColors"
import { platform, Text, View, type JSX } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import type { Operations as Transfers } from "./TransferWire"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { ownedServiceControls } from "../../core/Module/OwnedServiceControls"
import { messageError } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import ModulePage, { type ModuleTab } from "../ModulePage/Index"
import ServiceManager from "../ServiceManager/Index"
import { serviceInstallationTable } from "../ServiceManager/Installations"
import type { TerminalSessions } from "../Terminal/Sessions"
import { CatalogOperations } from "./CatalogOperations"
import VersionManager, { versionQueryMessages } from "./Index"
import { parallelArchiveSource } from "./ParallelArchiveSource"
import { versionTabs } from "./Navigation"
import { PackageSources } from "./PackageSources"

registerMessages("managedService", {
  empty: ["No Data", "暂无数据"],
  log: ["Log", "日志"],
})

interface Definition {
  module: string
  label: string
  homepage: string
  executable?: string
  releaseLabel?: string
  unrecognizedCandidate: boolean
  brew?: {
    sessions: TerminalSessions
    tap?: string
    tapCommand?: string
    tapAttempted?(record: boolean): Promise<boolean>
  }
}

// Opt-in for a single owned service with Static releases. Module-specific
// documents, tools, archives and supported package sources stay with the caller.
export function managedServicePages(client: ModuleClient<Installation, Transfers>, current: () => boolean, definition: Definition) {
  const { module, label, brew } = definition
  const navigation = versionTabs(true, "pageEntry")
  const table = serviceInstallationTable(module, label, client, current, {
    onSelectionLoaded: navigation.scanned,
    onScanned: () => syncInstalled(),
    catalogSelection: true, versionedNotes: true, showHidden: true, selectAfterStop: true, selectFirst: true, bindRowStop: true, restartEachSave: true, onError: messageError,
    switchVersion: (bin, interactive) => client.control("start", bin, interactive),
  })
  const { list, provider } = table
  provider.keepColumns = true
  provider.issueDetails = { neutralPath: false }
  provider.pathOverflow = true
  provider.commandsFirst = true
  provider.versionLabelOnly = true
  provider.announceSelection = platform.os === "macos"
  provider.rowActions = () => []
  const { source, removal, syncInstalled } = parallelArchiveSource(client, table, {
    localReleases: () => client.specific("localReleases", {}),
    query: { clear: true, emptyOnError: error => error instanceof BackendError && error.code === "network" },
    module, label: definition.releaseLabel ?? label,
    current, executable: definition.executable, localRemoval: client.removalIdentity, onError: messageError,
    refreshOnTransferEnd: true,
  })
  const RemovalPrompt = removal.view
  const catalogs = brew ? new PackageSources(platform.os, true, client, ["brew"], "availableVersion", !!brew.tapCommand) : undefined
  const operations = brew && catalogs ? new CatalogOperations(brew.sessions, catalogs, {
    module, label, inlineBrew: platform.os === "macos", tap: brew.tap, tapCommand: brew.tapCommand, tapAttempted: brew.tapAttempted, installed: list.refreshAfterChange,
  }) : undefined
  const versions = {
    static: source, catalogs, operations, homepage: { label, url: definition.homepage },
    insetLibrary: true, insetBrewLibrary: true, inlineProgress: true,
    queryMessages: versionQueryMessages, copyMessage: "versionTable.copySuccess",
  }
  const scan = () => list.scan(false)
  const controls = ownedServiceControls(list, scan, {
    switchVersion: true, selectOnStart: true, sidebarReasons: true, hideRunningWhileBusy: true,
    unrecognized: { candidate: definition.unrecognizedCandidate, message: () => t("serviceTable.versionNotFound") },
  })
  return {
    list,
    page: (tabs: ModuleTab[]) => () => {
      navigation.enter(table.savedSelection)
      return <DocumentColors.Provider value={{ ini: iniColors }}>
        <ModulePage elevated id={module + "-tabs"} tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />
      </DocumentColors.Provider>
    },
    serviceTab: (tools?: () => JSX.Element) => ({
      id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} headerHeight={59} inlineMenu showServiceStatus={false} onNavigate={navigation.choose} tools={tools}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{t("managedService.empty")}</Text>
          </View>} />,
    }),
    versionTab: {
      id: "versions", title: () => t("versions"), page: () => <><VersionManager provider={versions} headerHeight={59} /><RemovalPrompt /></>,
    },
    lifecycle: {
      ...controls,
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      tick: () => { void list.refreshStatus() },
      inUse: () => controls.monitor() || source.busy() || source.active() || !!operations?.pending() || !!brew?.sessions.owns(module),
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => {
        removal.close()
        source.dispose()
        operations?.dispose()
        catalogs?.dispose()
        list.invalidate()
      },
    },
  }
}
