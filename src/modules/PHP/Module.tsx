import { cleanup, platform, signal, View } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation, Service } from "../../bridge"
import ModulePage, { type ModuleTab } from "../../components/ModulePage/Index"
import type { FileOwner } from "../../components/ModulePage/VersionDocuments"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import VersionManager from "../../components/VersionManager/Index"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { BrewUpdates as BrewMetadata, PackageSources } from "../../components/VersionManager/PackageSources"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { commandModule } from "../../components/ServiceManager/CommandModule"
import ServiceManager from "../../components/ServiceManager/Index"
import { installationTable } from "../../components/ServiceManager/Installations"
import type { ModuleDefinition } from "../../core/AppModules"
import type { projectCreation } from "./Create/Page"
import { projectRuntimes } from "./ProjectRuntimes"
import { projectWorkspace } from "../../components/LanguageProjects/Module"
import { lazyService } from "../../core/Module/LazyService"
import { ProcessRuns } from "../../core/Module/ProcessRuns"
import { ConfigRestarts } from "../../core/Module/ConfigRestarts"
import type { MemberState, StartupTarget } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang/index"
import { ExtensionLists } from "./ExtensionLists"
import { ExtensionSourceView } from "./ExtensionSourceView"
import { ExtensionsView } from "./ExtensionsView"
import { phpDocuments, windowsPhpFiles } from "./Files"
import { VersionDrawer } from "./VersionDrawer"
import type { Operations } from "./Wire"

registerMessages("phpFiles", {
  extensions: ["Extensions", "扩展"],
  ini: ["Edit php.ini", "编辑 php.ini"],
  fpmLog: ["FPM Log", "FPM日志"],
  slowLog: ["Slow Log", "慢日志"],
})

registerMessages("php", {
  projects: ["PHP Projects", "PHP项目"],
  runtime: ["PHP version", "PHP 版本"],
  projectSwitchDisabledTip: [
    "PHP is a language module. Add a PHP project and enable its service option to use this switch. To run PHP for a website, use the PHP-FPM module.",
    "PHP 是语言模块。请先添加 PHP 项目并将其设为服务。要运行网站的 PHP 服务，请使用 PHP-FPM 模块。",
  ],
  cleanup: ["PHP was removed. Some files remain.", "已移除 PHP，仍有部分文件需要清理。"],
  conflict: ["Current source: {source}\nUninstall the current PHP version before switching sources.",
    "当前来源：{source}\n切换来源前，请先卸载当前 PHP 版本。"],
})

type Child = {
  tabs: ModuleTab[]
  pending(): boolean
  refreshInstalled(): void
  dispose(): void
}

export function createPhpModules(active: () => string, sessions: TerminalSessions, openLicense: () => void,
  createComposer?: (current: () => boolean, php: () => Installation[]) => Child, creation?: ReturnType<typeof projectCreation>) {
  let versionsList: ReturnType<typeof installationTable>["list"] | undefined
  let loaded = false
  const metadata: ModuleDefinition = {
    typeFlag: "php",
    moduleType: "language",
    label: { en: "PHP", zh: "PHP" },
    icon: "php",
    asideIcon: { size: 22, contain: true, expandedEndPadding: 8 },
    asideIndex: 5,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs", "versions", "packageCatalog", "projectServices", "terminal"],
  }
  if (platform.os === "windows") {
    const title = () => t("php.projects")
    const cli = commandModule(metadata, {
      secondary: () => active() === "php-fpm",
      documents: () => windowsPhpFiles(new ModuleClient<Installation, Operations>("php")),
      additional: createComposer,
      projects: {
        title,
        create: (current, list) => projectWorkspace("php", current, {
          title, runtimeLabel: () => t("php.runtime"), openLicense,
          noServices: "php.projectSwitchDisabledTip",
        }, { ...list, installations: () => projectRuntimes(list.installations(), true) }),
      },
    })
    const pools: ModuleDefinition = {
      ...cli, typeFlag: "php-fpm", label: {en: "PHP-FPM", zh: "PHP-FPM"}, asideIndex: 6,
      isService: false, isTray: false, capabilities: cli.capabilities?.filter(cap => cap === "installations"),
      groupControl: undefined, startupTargets: undefined, service: undefined, tick: undefined,
      monitor: undefined, dispose: undefined, refreshInstalled: undefined,
    }
    return [cli,pools]
  }
  const php: ModuleDefinition = lazyService(metadata, current => {
    const client = new ModuleClient<Installation, Operations>("php")
    const table = installationTable("php", "PHP", client, current)
    const { list, provider } = table
    versionsList = list
    const composer = createComposer?.(current, list.installations)
    const identified = (id: string, service: Service) => {
      if (service.bin && service.bin !== id) throw Error(t("serviceStatusUnavailable"))
      return { id, state: service.state, generation: service.generation, pid: service.pid, error: service.error }
    }
    const runs = new ProcessRuns({
      statuses: async () => (await client.specific("serviceStatuses", {}))
        .flatMap(item => item.bin ? [identified(item.bin, item)] : []),
      start: async bin => identified(bin, await client.startVersion(bin)),
      stop: async bin => identified(bin, await client.stopVersion(bin)),
      restart: async bin => identified(bin, await client.control("restart", bin)),
    }, current)
    const catalogs = new PackageSources(platform.os, true, client)
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "php", label: "PHP", warnSeries: true, tap: "shivammathur/php", portPresenceOnly: true, inlineBrew: true,
      tapAttempted: attempted => client.specific("brewInitiated", { attempted }),
      conflictTip: source => t("php.conflict", { source }),
      installed: async () => (await Promise.all([list.refreshAfterChange(), runs.refresh()])).every(Boolean),
    })
    const { source, removal } = managedArchiveSource("php", "PHP", client, table, {
      prefix: "static-php", executable: "sbin/php-fpm", refreshStatus: runs.refresh,
    })
    const Removal = removal.view
    const versions = { catalogs, operations, static: source,
      homepage: { label: "PHP", url: "https://windows.php.net/download/" } }
    const phpTab = signal(platform.os === "macos" ? "projects" : "service"), fpmTab = signal("service")
    const selectedTab = () => active() === "php" ? phpTab : fpmTab
    const opened = signal<Installation | undefined>(undefined)
    const configFlights = signal(0)
    const restartOwners = new Map<string, ConfigRestarts>()
    const summary = (): Service | null => {
      const item = runs.items().find(row => row.pid) ?? runs.state(list.selected())
      return item ? { ...item, bin: item.id } : null
    }
    const status = (bin: string): Service | null => {
      const item = runs.state(bin)
      if (item) return { ...item, bin }
      if (!runs.ready()) return null
      return { state: "stopped", bin, generation: 0, pid: null, error: null }
    }
    const operation = async (action: "start" | "stop" | "restart", bin: string) => {
      if (!bin) return false
      restartOwners.get(bin)?.cancel()
      const succeeded = await runs.run(bin, action)
      if (!succeeded && current()) fail(runs.rowError(bin) || runs.error() || t("serviceStatusUnavailable"))
      return succeeded
    }
    const fpmService: NonNullable<typeof provider.service> = {
      rowControlsOnly: true,
      status: summary,
      rowStatus: status,
      busy: bin => bin ? !!runs.pending(bin) || (!runs.ready() && !runs.owned(bin)) : runs.groupBusy(),
      run: operation,
    }
    const groupControl = async (action: "start" | "stop") => {
      const minor = (version: string) => version.split(".").slice(0, 2).join(".")
      const series = new Set(list.installations().filter(row => runs.owned(row.bin)).map(row => minor(row.version)))
      const bins = action === "stop" ? runs.items().filter(row => runs.owned(row.id)).map(row => row.id)
        : list.installations().filter(row => {
            const version = minor(row.version)
            if (series.has(version)) return false
            series.add(version)
            return true
          }).map(row => row.bin)
      return bins.length > 0 && (await Promise.all(bins.map(bin => operation(action, bin)))).every(Boolean)
    }
    const serviceState = (bin: string): MemberState => {
      const phase = runs.state(bin)?.state
      if (runs.pending(bin) || phase === "starting" || phase === "stopping") return "executing"
      return phase === "running" ? "running" : "stopped"
    }
    const fileVersion = () => opened() ?? list.current()
    const restartsFor = (bin: string) => {
      let owner = restartOwners.get(bin)
      if (!owner) {
        owner = new ConfigRestarts({
          status: () => status(bin),
          selected: () => bin,
          available: current,
          busy: () => !!runs.pending(bin),
          restart: client.restartSaved,
          observe: () => { void runs.refresh() },
          activity: delta => configFlights.update(count => count + delta),
          fail: error => fail(error),
        })
        restartOwners.set(bin, owner)
      }
      return owner
    }
    const save: FileOwner["save"] = async (text, revision, target) => {
      const committed = target.bin ? restartsFor(target.bin).capture() : undefined
      const value = await client.saveConfig(text, revision)
      if (value.revision !== revision) committed?.()
      return value
    }
    const { ini, fpm, dialogs } = phpDocuments(client, fileVersion, opened, save, configFlights)
    const extensions = new ExtensionLists(
      bin => client.specific("loadedExtensions", { bin }),
      bin => client.specific("extensionFiles", { bin }),
      (bin, list) => client.specific("extensionCatalog", { bin, list }),
      bin => new BrewMetadata((path, names) => client.brewUpdates(path, names, bin)),
    )
    // Main unmounts the router while a PTY is visible. Resume the clicked
    // row and source only after a terminal detour, never on a fresh row click.
    const resumeExtensions = new Map<boolean, Installation>()
    const servicePage = (pools: boolean) => {
      const resume = resumeExtensions.get(pools)
      resumeExtensions.delete(pools)
      const extensionFor = signal<Installation | null>(resume ?? null)
      let inSource = !!resume
      cleanup(() => {
        const selected = extensionFor()
        if (selected && inSource && sessions.current()?.target.namespace === "php")
          resumeExtensions.set(pools, selected)
      })
      const { panel, disabledFor, openIni, DisabledPanel, actions } = dialogs(pools, extensionFor.set)
      const ExtensionPanel = (props: { row: Installation }) => {
        const row = props.row, bin = row.bin
        const state = extensions.row(bin)
        void state.open()
        const iniTarget = async () => {
          const { kind } = await client.specific("documentTarget", { bin, document: "ini" })
          return { bin, kind }
        }
        const Packages = () => <ExtensionSourceView bin={bin} state={state} operations={operations}
          editing={!!panel()}
          readIni={async () => client.readConfig((await iniTarget()).kind)}
          saveIni={async (text, revision) => {
            configFlights.update(n => n + 1)
            try {
              const target = await iniTarget()
              const doc = ini.document(target)
              if (doc.dirty() || doc.saving()) throw Error(t("phpExtensionCopy.draft"))
              return await client.saveConfig(text, revision)
            } finally {
              configFlights.update(n => n - 1)
            }
          }} />
        return <ExtensionsView resume={inSource} sourceChanged={show => { inSource = show }} source={state.source.value()} sourceBusy={state.source.busy()} packages={Packages}
          packageBusy={state.packageBusy() ||
            (state.source.value() === "port" ? operations.portBusy() : operations.brewBusy())}
          packageRefresh={() => void state.loadPackages(true)}
          close={() => { inSource = false; extensionFor.set(null) }} openIni={() => openIni(row)}
          folder={() => void client.specific("extensionFolder", { bin, open: true }).catch(fail)}
          directory={state.folder.value()?.path ?? ""} directoryError={state.folder.error()}
          names={state.names.value() ?? []} busy={state.names.busy()} error={state.names.error() || state.source.error()}
          refresh={() => { void state.load(true) }} />
      }
      const display = {
        ...provider, name: pools ? "PHP-FPM" : "PHP", keepColumns: true, rowActions: actions,
        notes: pools ? undefined : provider.notes,
        service: pools ? fpmService : undefined,
      }
      return <>
        <ServiceManager provider={display} />
        <If when={!!disabledFor()}><DisabledPanel row={disabledFor()!} /></If>
        <If when={!!extensionFor()}><ExtensionPanel row={extensionFor()!} /></If>
        <If when={!!panel()}>
          <VersionDrawer panel={panel()!} close={() => panel.set(null)} />
        </If>
      </>
    }
    const versionTabs = platform.os === "macos" ? [{ id: "versions", title: () => t("versions"), page: () =>
      <><VersionManager provider={versions} /><Removal /></> }] : []
    const tabs = (pools: boolean) => [
      ...(!pools && platform.os === "macos" ? [{ id: "projects", title: () => t("php.projects"), page: projects.page! }] : []),
      { id: "service", title: () => t("service"), page: () => servicePage(pools) },
      ...versionTabs,
      ...(pools ? [] : composer?.tabs ?? []),
      ...(!pools && creation ? [creation.tab] : []),
    ]
    const phpTabs = tabs(false), fpmTabs = tabs(true)
    const scan = async () => {
      loaded = await list.scan(false)
      return loaded
    }
    const running = () => runs.items().some(item => item.state === "running")
    return {
      page: () => <ModulePage id="php-tabs" tabs={active() === "php" ? phpTabs : fpmTabs} selected={selectedTab()()} onChange={id => selectedTab().set(id)} />,
      initialize: async () => (await Promise.all([scan(), runs.refresh()])).every(Boolean),
      service: {
        fetching: runs.groupBusy,
        running,
        runningVersions: () => list.installations()
          .filter(row => runs.state(row.bin)?.state === "running").map(row => row.version),
        disabled: () => runs.groupBusy() || (!running() && (!runs.ready() || !list.installations().length)),
        disabledReason: () => runs.groupBusy() ? "busy" : !runs.ready() ? "serviceStatusUnavailable" : "notSelected",
        toggle: () => { void groupControl(running() ? "stop" : "start") },
      },
      groupControl,
      startupTargets: async (): Promise<StartupTarget[]> => {
        if (!await scan()) throw Error(list.scanError() || t("serviceStatusUnavailable"))
        if (!await runs.refresh()) throw Error(runs.error() || t("serviceStatusUnavailable"))
        return list.installations().map(row => ({
          kind: "service-version", identity: row.bin, path: row.installDir, legacyPath: row.installDir,
          bin: row.bin, label: row.version,
          state: () => serviceState(row.bin),
          async run(action) {
            if (!await operation(action, row.bin)) throw Error(runs.rowError(row.bin) || t("serviceStatusUnavailable"))
          },
        }))
      },
      monitor: runs.inUse,
      tick: () => { void runs.refresh() },
      refreshInstalled: () => { void list.refreshAfterChange(); composer?.refreshInstalled() },
      dirty: () => ini.dirty() || fpm.dirty(),
      inUse: () => operations.pending() || sessions.owns("php") || source.active() || source.busy() || !!composer?.pending() || runs.inUse() || ini.busy() || fpm.busy() || configFlights() > 0,
      dispose: () => {
        for (const owner of restartOwners.values()) owner.cancel()
        composer?.dispose()
        source.dispose()
        operations.dispose()
        extensions.dispose()
        catalogs.dispose()
        list.invalidate()
      },
    }
  })
  // PHP-FPM and the PHP installation view reach the same provider and foreground owners.
  const projects: ModuleDefinition = lazyService(php, current => projectWorkspace("php", current, {
    title: () => t("php.projects"), runtimeLabel: () => t("php.runtime"), openLicense,
    noServices: "php.projectSwitchDisabledTip",
    interactiveSudo: true,
  }, {
    installations: () => projectRuntimes(versionsList?.installations() ?? []),
    scanError: () => versionsList?.scanError() ?? "",
    scan: () => loaded && !versionsList?.scanError() && !versionsList?.fetching()
      ? Promise.resolve(true) : versionsList?.scan(false) ?? Promise.resolve(false),
  }))
  const phpFpm = {
    ...php, typeFlag: "php-fpm", label: { en: "PHP-FPM", zh: "PHP-FPM" }, asideIndex: 6,
    capabilities: php.capabilities?.filter(item => item !== "projectServices" && item !== "terminal"),
    dispose: undefined, refreshInstalled: undefined,
    async canSetVisibility(visible: boolean) {
      // The shared CLI entry stays independent. A cold provider owns no pools.
      if (visible || !php.monitor?.()) return true
      if (php.service?.disabled()) {
        notify("busy")
        return false
      }
      // A different pool can start while the previous group is stopping.
      return !!await php.groupControl?.("stop", false) && !php.monitor()
    },
  }
  if (platform.os !== "macos") return [{
    ...php, service: undefined, groupControl: undefined, startupTargets: undefined, tick: undefined, monitor: undefined,
  }, phpFpm]
  const cli = {
    ...php, service: projects.service, groupControl: projects.groupControl, startupTargets: projects.startupTargets,
    tick: projects.tick, monitor: projects.monitor,
    initialize: () => {
      // Pool discovery must not hold up a tray request to stop a CLI project.
      if (active() === "php") void Promise.resolve(php.initialize?.()).catch(fail)
      return projects.initialize?.()
    },
    inUse: () => !!php.inUse?.() || !!projects.inUse?.() || !!creation?.busy(),
    dirty: () => !!php.dirty?.() || !!projects.dirty?.(),
    dispose: () => { creation?.dispose(); projects.dispose?.(); php.dispose?.(); versionsList = undefined },
  }
  return [cli, phpFpm]
}
