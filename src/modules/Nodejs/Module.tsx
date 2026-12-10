import { signal } from "nsh"
import { Projects } from "./Projects"
import { ProjectStore } from "./ProjectStore"
import type { Operations } from "./Wire"
import { request, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { ModuleDefinition } from "../../core/AppModules"
import { lazyModule } from "../../core/Module/LazyService"
import { InstallationsController } from "../../core/Module/ModuleInstalledItem"
import { VersionPreferencesStore, type VersionPreferences } from "../../core/Module/VersionPreferences"
import { fail } from "../../core/Notification"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import type { ServiceManagerProvider } from "../../components/ServiceManager/Provider"
import { t } from "../../lang/index"

function installedVersions(current: () => boolean) {
  const node = new ModuleClient<Installation, Operations>("node")
  const preferences = new VersionPreferencesStore(
    "node",
    {
      read: () => request<VersionPreferences>("nodePreferences.get"),
      save: (values) => request<VersionPreferences>("nodePreferences.save", values),
    },
    current,
  )
  const list = new InstallationsController<Installation>(
    {
      scan: async (force) => {
        await preferences.load()
        if (!current()) return []
        return node.scanReport(preferences.directories(), force)
      },
      confirmedSelection: preferences.confirmed,
      fail,
    },
    current,
  )
  const verified = (bin: string) => list.installations().some((item) => item.bin === bin)
  const select = async (bin: string) => {
    try {
      await preferences.choose(bin, verified)
      if (current()) list.selected.set(verified(preferences.confirmed()) ? preferences.confirmed() : "")
    } catch (error) {
      if (current()) fail(error)
    }
  }
  const provider: ServiceManagerProvider<Installation> = {
    name: "NodeJS",
    installations: list.installations,
    issues: list.issues,
    staleInstallations: list.staleInstallations,
    scanError: list.scanError,
    selected: list.selected,
    selectVersion: (bin) => void select(bin),
    openInstallation: node.openInstallation,
    fetching: list.fetching,
    scan: list.scan,
    environment: true,
    aliases: true,
    notes: { get: preferences.note, save: preferences.saveNote },
    directories: {
      get: preferences.directories,
      choose: node.chooseScanDirectory,
      save: async (dirs) => {
        await preferences.saveDirectories(dirs)
        if (current()) await list.refreshAfterChange()
      },
    },
  }
  return { list, provider, node }
}

export function createNodeModule(): ModuleDefinition {
  return lazyModule(
    {
      typeFlag: "node",
      moduleType: "language",
      label: { en: "NodeJS", zh: "NodeJS" },
      icon: "nodejs",
      asideIndex: 17,
      isService: true,
      isTray: true,
      capabilities: ["installations"],
    },
    (current) => {
      const { list, provider, node } = installedVersions(current)
      const projects = new ProjectStore(
        {
          read: () => node.specific("projects", {}),
          save: (revision, project) => node.specific("saveProject", { revision, project }),
          remove: (revision, id) => node.specific("removeProject", { revision, id }),
        },
        current,
      )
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
        initialize: () => (tab() === "service" ? loadInstalled() : projects.load()),
        dirty,
        inUse: () => projects.busy(),
        refreshInstalled: () => {
          if (installedLoaded || list.fetching()) void list.refreshAfterChange()
        },
        dispose: list.invalidate,
      }
    },
  )
}
