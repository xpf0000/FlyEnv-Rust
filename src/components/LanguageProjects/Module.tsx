import type { StaticController } from "../../core/Module/ModuleStaticItem"
import type { StartupTarget } from "../../core/Module/StartupTargets"
import { platform, signal } from "nsh"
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
import ServiceManager from "../ServiceManager/Index"
import { installationTable } from "../ServiceManager/Installations"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"
import type { TerminalSessions } from "../Terminal/Sessions"
import { CatalogOperations } from "../VersionManager/CatalogOperations"
import { managedArchiveSource } from "../VersionManager/ManagedArchiveSource"
import { type Manager, PackageSources } from "../VersionManager/PackageSources"
import VersionManager from "../VersionManager/Index"
import type { StaticSource } from "../VersionManager/Provider"

type Options = {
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
  issueVersion?: (issue: InstallationIssue) => string | undefined
  catalogHomepage?: string
  portPresenceOnly?: boolean
  staticSource?: (refreshInstalled: () => Promise<boolean>) => StaticController
  additional?: (
    refreshInstalled: () => Promise<boolean>,
    current: () => boolean,
    forgetRemoved: (bin: string) => Promise<void>,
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

export function languageProjectModule(metadata: Parameters<typeof lazyModule>[0], options: Options): ModuleDefinition {
  const definition = lazyModule(metadata, (current) => {
    const client = new ModuleClient<Installation, Operations>(metadata.typeFlag)
    const table = installationTable(metadata.typeFlag, metadata.label.en, client, current)
    const { list, provider } = table
    // ServiceManager/base.vue always renders the six runtime columns.
    provider.keepColumns = true
    provider.issueVersion = options.issueVersion
    const archive = options.archiveHomepage !== undefined
      ? managedArchiveSource(metadata.typeFlag, metadata.label.en, client, table, options.archiveExecutable
        ? { prefix: options.archivePrefix ?? metadata.typeFlag, executable: options.archiveExecutable }
        : undefined)
      : undefined
    const RemovalPrompt = archive?.removal.view
    const staticSource = archive?.source ?? options.staticSource?.(list.refreshAfterChange)
    const catalogs = options.catalogSessions ? new PackageSources(platform.os, !!staticSource, client, options.managers) : undefined
    const operations = options.catalogSessions && catalogs?.options.length
      ? new CatalogOperations(options.catalogSessions, catalogs, {
          module: metadata.typeFlag,
          label: metadata.label.en,
          installed: list.refreshAfterChange,
          portPresenceOnly: options.portPresenceOnly,
        })
      : undefined
    const homepage = options.archiveHomepage ?? options.catalogHomepage
    const versions = staticSource || (catalogs && operations) ? {
      catalogs, operations, static: staticSource,
      homepage: homepage ? { label: metadata.label.en, url: homepage } : undefined,
    } : undefined
    const additional = options.additional?.(list.refreshAfterChange, current, table.forgetRemoved, staticSource)
    const tab = signal("projects")
    let installedLoaded = false
    const loadInstalled = async () => {
      if (!installedLoaded || list.scanError()) installedLoaded = await list.scan(false)
      return installedLoaded
    }
    const workspace = projectWorkspace(metadata.typeFlag, current, options, {
      installations: list.installations, scanError: list.scanError, scan: loadInstalled,
    }, client)
    const tabs = [
      { id: "projects", title: options.title, page: workspace.page },
      { id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider}
        onNavigate={versions || additional?.tabs.some(item => item.id === "versions") ? tab.set : undefined} /> },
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
      inUse: () => workspace.inUse() || !!operations?.pending() ||
        !!options.catalogSessions?.owns(metadata.typeFlag) || !!options.inUse?.() || !!additional?.pending?.() ||
        !!staticSource?.active() || !!staticSource?.busy(),
      refreshInstalled: () => {
        if (installedLoaded || list.fetching()) void list.refreshAfterChange()
        additional?.refreshInstalled?.()
      },
      dispose: () => {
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
    saved: file => notify("saved", file.path),
  }, current)
  const projects = new ProjectStore(
    {
      read: async () => {
        const result = await client.specific("projects", {})
        if (current() && result.environmentError)
          notify("languageProjects.shellSyncFailed", result.environmentError, true)
        return result
      },
      save: async (revision, project, fullEdit) => {
        const args = { revision, project: options.presets?.forSave?.(project, fullEdit) ?? options.presets?.generate(project) ?? project, fullEdit }
        const result = await client.specific("saveProject", args).catch(async error => {
          if (!current() || !(error instanceof BackendError) || error.code !== "shellPermission") throw error
          const path = error.message
          if (!path.startsWith("/")) throw error
          const approved = await confirm(t("languageProjects.trustTitle"), t("languageProjects.trustDirectory", { path }))
          if (!approved || !current()) return undefined
          return client.specific("saveProject", { ...args, shellDirectory: path })
        })
        if (current() && result?.environmentError) {
          notify("languageProjects.environmentWriteFailed", result.environmentError, true)
        }
        return result
      },
      move: (revision, id, index) => client.specific("moveProject", { revision, id, index }),
      remove: (revision, id) => client.specific("removeProject", { revision, id }),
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
