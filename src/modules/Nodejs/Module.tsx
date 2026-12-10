import type { StartupTarget } from "../../core/Module/StartupTargets"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { signal } from "nsh"
import { ProjectDocuments } from "./ProjectDocuments"
import { confirm } from "../../components/UI/index"
import { Projects } from "./Projects"
import { ProjectRuns } from "./ProjectRuns"
import { ProjectStore } from "./ProjectStore"
import type { Operations } from "./Wire"
import { type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { ModuleDefinition } from "../../core/AppModules"
import { lazyModule } from "../../core/Module/LazyService"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { installationTable } from "../../components/ServiceManager/Installations"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"

export function createNodeModule(sessions: TerminalSessions): ModuleDefinition {
  return lazyModule(
    {
      typeFlag: "node",
      moduleType: "language",
      label: { en: "NodeJS", zh: "NodeJS" },
      icon: "nodejs",
      asideIndex: 17,
      isService: true,
      isTray: true,
      capabilities: ["installations", "projectServices", "config", "logs", "terminal"],
    },
    (current) => {
      const node = new ModuleClient<Installation, Operations>("node")
      const { list, provider } = installationTable("node", "NodeJS", node, current)
      const files = new ProjectDocuments({
        list: id => node.specific("projectFiles", {id}),
        read: key => node.readConfig(key),
        save: node.saveConfig,
        discard: () => confirm(t("modified"), t("nodeProjects.discardDocument")),
        saved: file => notify("saved", file.path),
      }, current)
      const projects = new ProjectStore(
        {
          read: () => node.specific("projects", {}),
          save: (revision, project) => node.specific("saveProject", { revision, project }),
          remove: (revision, id) => node.specific("removeProject", { revision, id }),
        },
        current,
      )
      const runs = new ProjectRuns(
        {
          statuses: () => node.specific("projectStatuses", {}),
          start: (id, expectedPath) => node.specific("projectStart", { id, expectedPath }),
          stop: (id, expectedPath) => node.specific("projectStop", { id, expectedPath }),
        },
        current,
        fail,
      )
      const services = () => projects.snapshot()?.items.filter((item) => item.isService) ?? []
      const hasRunning = () => services().some((item) => runs.owned(item.id))
      const tab = signal("projects"),
        dirty = signal(false)
      let installedLoaded = false
      const loadInstalled = async () => {
        if (!installedLoaded || list.scanError()) installedLoaded = await list.scan(false)
        return installedLoaded
      }
      const tabs = [
        {
          id: "projects",
          title: () => t("nodeProjects.title"),
          page: () => (
            <Projects
              store={projects}
              files={files}
              client={node}
              runs={runs}
              sessions={sessions}
              installations={list.installations}
              scanError={list.scanError}
              scan={loadInstalled}
              dirty={dirty.set}
            />
          ),
        },
        { id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} /> },
      ]
      const choose = (id: string) => {
        tab.set(id)
        if (id === "service") void loadInstalled()
      }
      return {
        page: () => <ModulePage id="node-tabs" tabs={tabs} selected={tab()} onChange={choose} />,
        groupControl: action => runs.runGroup(services(), action),
        startupTargets: async (): Promise<StartupTarget[]> => {
          const [rows, ready] = await Promise.all([node.specific("groupProjects", {}), runs.refresh()])
          if (!ready) throw new Error(runs.error())
          return rows.map(row => ({
            kind: "language-project", identity: row.id, path: row.path, label: row.label || row.path, port: row.port,
            state: () => {
              const phase = runs.state(row.id)?.state
              if (runs.pending(row.id) || phase === "starting" || phase === "stopping") return "executing"
              return phase === "running" ? "running" : "stopped"
            },
            async run(action) {
              if (!await runs.run(row.id, action, row.path)) throw new Error(runs.rowError(row.id) || "Project operation failed")
            },
          }))
        },
        initialize: async () => {
          const [loaded, status] = await Promise.all([projects.load(), runs.refresh()])
          if (tab() === "service") await loadInstalled()
          return loaded && status
        },
        service: {
          running: hasRunning,
          disabled: () =>
            projects.busy() ||
            runs.groupBusy() ||
            !services().length ||
            (!runs.ready() && !hasRunning()),
          disabledReason: () =>
            runs.groupBusy()
              ? "busy"
              : !runs.ready()
                ? "serviceStatusUnavailable"
                : !services().length
                  ? "nodeProjects.noServices"
                  : undefined,
          toggle: () => {
            void runs.toggleGroup(services())
          },
        },
        monitor: runs.inUse,
        tick: () => {
          void runs.refresh()
        },
        dirty: () => dirty() || files.dirty(),
        inUse: () => projects.busy() || runs.inUse() || files.saving() || sessions.owns("node"),
        refreshInstalled: () => {
          if (installedLoaded || list.fetching()) void list.refreshAfterChange()
        },
        dispose: list.invalidate,
      }
    },
  )
}
