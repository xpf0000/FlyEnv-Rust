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
  const node = new ModuleClient("node")
  const preferences = new VersionPreferencesStore("node", {
    read: () => request<VersionPreferences>("nodePreferences.get"),
    save: values => request<VersionPreferences>("nodePreferences.save", values),
  }, current)
  const list = new InstallationsController<Installation>({
    scan: async force => {
      await preferences.load()
      if (!current()) return []
      return node.scanReport(preferences.directories(), force)
    },
    confirmedSelection: preferences.confirmed,
    fail,
  }, current)
  const verified = (bin: string) => list.installations().some(item => item.bin === bin)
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
    selectVersion: bin => void select(bin),
    openInstallation: node.openInstallation,
    fetching: list.fetching,
    scan: list.scan,
    environment: true,
    aliases: true,
    notes: { get: preferences.note, save: preferences.saveNote },
    directories: {
      get: preferences.directories,
      choose: node.chooseScanDirectory,
      save: async dirs => {
        await preferences.saveDirectories(dirs)
        if (current()) await list.refreshAfterChange()
      },
    },
  }
  return { list, provider }
}

export function createNodeModule(): ModuleDefinition {
  return lazyModule({
    typeFlag: "node",
    moduleType: "language",
    label: { en: "NodeJS", zh: "NodeJS" },
    icon: "nodejs",
    asideIndex: 17,
    isService: true,
    isTray: true,
    capabilities: ["installations"],
  }, current => {
    const { list, provider } = installedVersions(current)
    const tabs = [{ id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} /> }]
    return {
      page: () => <ModulePage id="node-tabs" tabs={tabs} selected="service" onChange={() => {}} />,
      initialize: () => list.scan(false),
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: list.invalidate,
    }
  })
}
