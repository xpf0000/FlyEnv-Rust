import type { NoteIdentity } from "../../core/Module/VersionPreferences"
import type { StaticController } from "../../core/Module/ModuleStaticItem"
import type { StartupTarget } from "../../core/Module/StartupTargets"
import { platform, signal } from "nsh"
import { saveEnvironment, shellWarnings } from "./Environment"
import { ProjectDocuments } from "./ProjectDocuments"
import { confirm } from "../UI/index"
import { Projects, type HeaderAction, type RowAction } from "./Projects"
import type { LaunchPresets } from "./ProjectEditor"
import { ProjectRuns } from "./ProjectRuns"
import { ProjectStore } from "./ProjectStore"
import type { LanguageProject, Operations, ProjectOpenTarget } from "./Wire"
import { BackendError, type Installation, type InstallationIssue } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { ModuleDefinition } from "../../core/AppModules"
import { lazyModule } from "../../core/Module/LazyService"
import ModulePage, { type ModuleTab } from "../ModulePage/Index"
import { runtimeServiceTable } from "./RuntimeService"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"
import type { TerminalSessions } from "../Terminal/Sessions"
import { CatalogOperations } from "../VersionManager/CatalogOperations"
import { managedArchiveSource } from "../VersionManager/ManagedArchiveSource"
import { type Manager, PackageSources } from "../VersionManager/PackageSources"
import VersionManager from "../VersionManager/Index"
import type { ExtraSource, StaticSource } from "../VersionManager/Provider"

type Options = {
  /** Opt in to the installed Windows launcher and its project and alias actions. */
  windowsInstalled?: boolean
  openLicense: () => void
  title: () => string
  runtimeLabel: () => string
  headerAction?: HeaderAction
  rowAction?: RowAction
  presets?: LaunchPresets
  editor?: ProjectOpenTarget
  creation?: {tab: ModuleTab; busy(): boolean; dispose(): void}
  inUse?: () => boolean
  catalogSessions?: TerminalSessions
  managers?: readonly Manager[]
  /** Set null for a managed source without the optional website button. */
  archiveHomepage?: string | null
  archiveExecutable?: string
  archivePrefix?: string
  archiveLayout?: Parameters<typeof managedArchiveSource>[4]
  serviceTitle?: string
  originalNoteVersion?: (version: string) => string | undefined
  sdkman?: (current: () => boolean, refreshInstalled: () => Promise<boolean>) => ExtraSource
  issueVersion?: (issue: InstallationIssue) => string | undefined
  catalogHomepage?: string
  portPresenceOnly?: boolean
  staticSource?: (refreshInstalled: () => Promise<boolean>) => StaticController
  additional?: (
    refreshInstalled: () => Promise<boolean>,
    current: () => boolean,
    forgetRemoved: (bin: string, row?: NoteIdentity) => Promise<void>,
    releases?: StaticSource,
  ) => {
    tabs: ModuleTab[]
    beforeCreation?: boolean
    dirty?: () => boolean
    pending?: () => boolean
    refreshInstalled?: () => void
    dispose?: () => void
  }
}

export function languageProjectModule(base: Parameters<typeof lazyModule>[0], source: Options): ModuleDefinition {
  const installedOnly = platform.os === "windows" && source.windowsInstalled
  const metadata: typeof base = installedOnly
    ? { ...base, capabilities: ["installations", "projectServices", "config", "logs"] }
    : base
  const options: Options = installedOnly ? {
    openLicense: source.openLicense, title: source.title, runtimeLabel: source.runtimeLabel,
    editor: source.editor, presets: source.presets, issueVersion: source.issueVersion, originalNoteVersion: source.originalNoteVersion,
  } : source
  const definition = lazyModule(metadata, (current) => {
    const client = new ModuleClient<Installation, Operations>(metadata.typeFlag)
    const table = runtimeServiceTable(metadata.typeFlag, options.serviceTitle ?? metadata.label.en, client, current, options.originalNoteVersion)
    const { list, provider } = table
    provider.issueVersion = options.issueVersion
    const archive = options.archiveHomepage !== undefined
      ? managedArchiveSource(metadata.typeFlag, metadata.label.en, client, table, {
          ...(options.archiveLayout ?? (options.archiveExecutable
            ? { prefix: options.archivePrefix ?? metadata.typeFlag, executable: options.archiveExecutable }
            : {})),
          localRemoval: platform.os === "macos" ? client.removalIdentity : undefined,
          refreshOnTransferEnd: platform.os === "macos",
        })
      : undefined
    const RemovalPrompt = archive?.removal.view
    const staticSource = archive?.source ?? options.staticSource?.(list.refreshAfterChange)
    const catalogs = options.catalogSessions ? new PackageSources(platform.os, !!staticSource, client, options.managers) : undefined
    const operations = options.catalogSessions && catalogs?.options.length
      ? new CatalogOperations(options.catalogSessions, catalogs, {
          module: metadata.typeFlag,
          label: metadata.label.en,
          installed: list.refreshAfterChange,
          brewInstalled: platform.os === "macos" ? table.refreshPreservingPreferences : undefined,
          portPresenceOnly: options.portPresenceOnly,
          inlineBrew: platform.os === "macos",
        })
      : undefined
    const homepage = options.archiveHomepage ?? options.catalogHomepage
    const sdkman = options.sdkman?.(current, list.refreshAfterChange)
    const sdkmanSelected = signal(false)
    const versions = staticSource || (catalogs && operations) ? {
      catalogs, operations, static: staticSource, insetLibrary: platform.os === "macos",
      extra: sdkman && { ...sdkman, id: "sdkman", title: "SDKMAN", selected: sdkmanSelected, select: sdkmanSelected.set },
      homepage: homepage ? { label: metadata.label.en, url: homepage } : undefined,
    } : undefined
    const additional = options.additional?.(list.refreshAfterChange, current, table.forgetRemoved, staticSource)
    const tab = signal("projects")
    let installedLoaded = false
    const loadInstalled = async () => {
      if (!installedLoaded || list.scanError()) installedLoaded = await list.scan(false)
      return installedLoaded
    }
    const workspace = projectWorkspace(metadata.typeFlag, current, { ...options, runtimeProjects: true, interactiveSudo: platform.os === "macos" }, {
      installations: list.installations, scanError: list.scanError, scan: loadInstalled,
    }, client)
    const tabs = [
      { id: "projects", title: options.title, page: workspace.page },
      { id: "service", title: () => t("service"), page: table.page },
      ...(versions ? [{ id: "versions", title: () => t("versions"),
        page: RemovalPrompt
          ? () => <><VersionManager provider={versions} /><RemovalPrompt /></>
          : () => <VersionManager provider={versions} /> }] : []),
      ...(additional?.beforeCreation ? additional.tabs : []),
      ...(options.creation ? [options.creation.tab] : []),
      ...(!additional?.beforeCreation ? additional?.tabs ?? [] : []),
    ]
    const choose = (id: string) => {
      tab.set(id)
      if (id === "service") void loadInstalled()
    }
    return {
      page: () => <ModulePage id={metadata.typeFlag + "-tabs"} tabs={tabs} selected={tab()} onChange={choose} />,
      groupControl: workspace.groupControl,
      startupTargets: workspace.startupTargets,
      initialize: async () => {
        const ready = await workspace.initialize()
        if (tab() === "service") await loadInstalled()
        return ready
      },
      service: workspace.service,
      monitor: workspace.monitor,
      tick: workspace.tick,
      dirty: () => workspace.dirty() || !!additional?.dirty?.(),
      inUse: () => workspace.inUse() || !!operations?.pending() || !!sdkman?.pending() ||
        !!options.catalogSessions?.owns(metadata.typeFlag) || !!options.inUse?.() || !!additional?.pending?.() ||
        !!staticSource?.active() || !!staticSource?.busy(),
      refreshInstalled: () => {
        if (installedLoaded || list.fetching()) void list.refreshAfterChange()
        additional?.refreshInstalled?.()
      },
      dispose: () => {
        sdkman?.dispose()
        operations?.dispose()
        archive?.removal.close()
        staticSource?.dispose()
        additional?.dispose?.()
        catalogs?.dispose()
        list.invalidate()
      },
    }
  })
  // Site can launch a creation task before this module has ever been opened.
  const creation = options.creation
  if (!creation) return definition
  return {
    ...definition,
    inUse: () => creation.busy() || !!definition.inUse?.(),
    dispose: () => { creation.dispose(); definition.dispose?.() },
  }
}

// Project services own their files, processes and startup identities even
// when a language also has a separate service manager for installed versions.
export function projectWorkspace(
  idModule: string,
  current: () => boolean,
  options: Pick<Options, "openLicense" | "title" | "runtimeLabel" | "headerAction" | "rowAction" | "editor" | "presets"> & {
    runtimeProjects?: boolean
    noServices?: string
    interactiveSudo?: boolean
  },
  list: { installations(): Installation[]; scanError(): string; scan(): Promise<boolean> },
  client = new ModuleClient<Installation, Operations>(idModule),
) {
  const files = new ProjectDocuments({
    list: id => client.specific("projectFiles", {id}),
    read: key => client.readConfig(key),
    save: client.saveConfig,
    missingMessage: error => error instanceof BackendError && ["missing", "permission"].includes(error.code)
      ? t("languageProjects.missingEnvironment") : undefined,
    discard: () => confirm(t("modified"), t("languageProjects.discardDocument")),
    saved: file => {
      if (options.runtimeProjects && platform.os === "macos")
        notify("success", undefined, false, undefined, files.closeCurrentFile())
      else notify("saved", file.path)
    },
  }, current)
  const projects = new ProjectStore(
    {
      read: async () => {
        const result = await client.specific("projects", {})
        shellWarnings(result, true)
        if (current() && result.environmentError)
          notify(platform.os === "windows" ? "languageProjects.windowsSyncFailed" : "languageProjects.shellSyncFailed", result.environmentError, true)
        return result
      },
      save: async (revision, project, fullEdit) => {
        const interactive = options.runtimeProjects && options.interactiveSudo &&
          !!project.id && project.isService && project.isSudo
        const args = {
          revision, fullEdit,
          project: options.presets?.forSave?.(project, fullEdit) ?? options.presets?.generate(project) ?? project,
          ...(interactive ? { interactiveRestart: true } : {}),
        }
        const result = await saveEnvironment(args, request => client.specific("saveProject", request), current)
        if (interactive && current() && result?.terminalRestart) {
          // The document is already saved. A failed terminal dispatch must not
          // reject the save, retain the old revision or trigger another write.
          try {
            const state = await runs.terminalAfterSave(project, result)
            if (current() && state === "dispatched") notify("languageProjects.dispatched")
          } catch (error) {
            if (current()) fail(error)
          }
          delete result.terminalRestart
        }
        if (current() && result?.environmentError) {
          notify("languageProjects.environmentWriteFailed", result.environmentError, true)
        }
        return result
      },
      move: (revision, id, index) => client.specific("moveProject", { revision, id, index }),
      remove: async (revision, id) => {
        const result = await client.specific("removeProject", { revision, id })
        shellWarnings(result)
        return result
      },
    },
    current,
  )
  const runs = new ProjectRuns(
    {
      statuses: () => client.specific("projectStatuses", {}),
      start: (id, expectedPath) => client.specific("projectStart", { id, expectedPath }),
      stop: (id, expectedPath) => client.specific("projectStop", { id, expectedPath }),
    },
    current,
    fail,
    (id, revision) => client.specific("projectTerminal", {id, revision}),
    options.runtimeProjects,
  )
  const services = () => projects.snapshot()?.items.filter((item) => item.isService) ?? []
  const dispatchGroupProject = async (id: string, revision: string) => {
    if (await runs.terminal(id, revision)) {
      if (runs.owned(id)) return
      throw new Error(t("languageProjects.dispatched"))
    }
    throw new Error(t("operationFailed"))
  }
  const terminalStart = (interactive: boolean) => {
    const revision = projects.snapshot()?.revision
    if (interactive && options.interactiveSudo && revision)
      return (item: LanguageProject) => dispatchGroupProject(item.id, revision)
  }
  // A startup group can start a service before the editor has read any rows.
  const hasRunning = () => runs.items().some(item => runs.owned(item.id))
  const dirty = signal(false)
  const page = () => (
    <Projects
      store={projects}
      openLicense={options.openLicense}
      files={files}
      client={client}
      runs={runs}
      moduleId={idModule}
      title={options.title()}
      runtimeLabel={options.runtimeLabel()}
      headerAction={options.headerAction}
      rowAction={options.rowAction}
      presets={options.presets}
      runtimeProjects={options.runtimeProjects}
      interactiveSudo={options.interactiveSudo}
      editor={options.editor}
      open={(revision, id, target) => client.specific("openProject", { revision, id, target })}
      installations={list.installations}
      scanError={list.scanError}
      scan={list.scan}
      dirty={dirty.set}
    />
  )
  return {
    page,
    groupControl: (action: "start" | "stop", interactive: boolean) =>
      runs.runGroup(services(), action, terminalStart(interactive)),
    startupTargets: async (): Promise<StartupTarget[]> => {
      const query = options.interactiveSudo ? { includeTerminalRevision: true } : {}
      const [rows, ready] = await Promise.all([client.specific("groupProjects", query), runs.refresh()])
      if (!ready) throw new Error(runs.error())
      return rows.map(row => ({
        kind: "language-project", identity: row.id, path: row.path, label: row.label || row.path, port: row.port || undefined,
        state: () => {
          const phase = runs.state(row.id)?.state
          if (runs.busy(row.id) || phase === "starting" || phase === "stopping") return "executing"
          return phase === "running" ? "running" : "stopped"
        },
        async run(action, interactive) {
          if (action === "start" && interactive && options.interactiveSudo && row.terminalRevision)
            return dispatchGroupProject(row.id, row.terminalRevision)
          if (!await runs.run(row.id, action, row.path)) throw new Error(runs.rowError(row.id) || "Project operation failed")
        },
      }))
    },
    initialize: async () => {
      const [loaded, status] = await Promise.all([projects.load(), runs.refresh()])
      return loaded && status
    },
    service: {
      fetching: () => runs.groupBusy() || runs.anyDispatch(),
      running: hasRunning,
      disabled: () =>
        projects.busy() ||
        runs.groupBusy() || runs.anyDispatch() ||
        !services().length ||
        (!runs.ready() && !hasRunning()),
      disabledReason: () =>
        projects.fetching() ? "languageProjects.loading" :
        projects.busy() || runs.groupBusy() || runs.anyDispatch()
          ? "languageProjects.busy"
          : !runs.ready()
            ? "serviceStatusUnavailable"
            : !services().length
              ? options.noServices ?? "languageProjects.noServices"
              : undefined,
      toggle: () => {
        void runs.toggleGroup(services(), terminalStart(true)).then(ok => {
          if (current() && ok) notify("success")
        }).catch(error => {
          if (current()) fail(error)
        })
      },
    },
    monitor: runs.inUse,
    tick: () => {
      void runs.refresh()
    },
    dirty: () => dirty() || files.dirty(),
    inUse: () => projects.busy() || runs.anyDispatch() || runs.inUse() || files.saving(),
  }
}
