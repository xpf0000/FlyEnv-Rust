import { request, type Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { InstallationsController } from "../../core/Module/ModuleInstalledItem"
import { VersionPreferencesStore, type VersionPreferences } from "../../core/Module/VersionPreferences"
import { fail } from "../../core/Notification"
import type { ServiceManagerProvider } from "./Provider"

export function installationTable(module: string, name: string, client: Pick<ModuleClient, "scanReport" | "chooseScanDirectory" | "openInstallation">, current: () => boolean) {
  const preferences = new VersionPreferencesStore(
    module,
    {
      read: () => request<VersionPreferences>(module + "Preferences.get"),
      save: (values) => request<VersionPreferences>(module + "Preferences.save", values),
    },
    current,
  )
  const list = new InstallationsController<Installation>(
    {
      scan: async (force) => {
        await preferences.load()
        if (!current()) return []
        return client.scanReport(preferences.directories(), force)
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
    name,
    installations: list.installations,
    issues: list.issues,
    staleInstallations: list.staleInstallations,
    scanError: list.scanError,
    selected: list.selected,
    selectVersion: (bin) => void select(bin),
    openInstallation: client.openInstallation,
    fetching: list.fetching,
    scan: list.scan,
    environment: true,
    aliases: true,
    notes: { get: preferences.note, save: preferences.saveNote },
    directories: {
      get: preferences.directories,
      choose: client.chooseScanDirectory,
      save: async (dirs) => {
        await preferences.saveDirectories(dirs)
        if (current()) await list.refreshAfterChange()
      },
    },
  }
  return { list, provider }
}
