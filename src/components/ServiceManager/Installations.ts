import { request, type Installation, type Service } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { InstalledController, InstallationsController } from "../../core/Module/ModuleInstalledItem"
import { VersionPreferencesStore, type VersionPreferences } from "../../core/Module/VersionPreferences"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"
import type { ServiceManagerProvider } from "./Provider"

type TableClient = Pick<ModuleClient, "scanReport" | "chooseScanDirectory" | "openInstallation">

function discovery(module: string, client: TableClient, current: () => boolean, selectFirst = false) {
  const preferences = new VersionPreferencesStore(
    module,
    {
      read: () => request<VersionPreferences>(module + "Preferences.get"),
      save: (values) => request<VersionPreferences>(module + "Preferences.save", values),
    },
    current,
  )
  let removed: { bin: string } | undefined
  return {
    preferences,
    forgetRemoved: async (bin: string) => {
      try {
        await preferences.forgetRemoved(bin)
      } finally {
        // The deletion already committed. Even a failed note write must not
        // prevent the independent refresh of surviving installations.
        if (current()) removed = { bin }
      }
    },
    scan: async (force = true) => {
      const pending = removed
      await preferences.load()
      if (!current()) return []
      const report = await client.scanReport(preferences.directories(), force)
      if ((pending || selectFirst) && pending === removed && current() && !report.error) {
        const remaining = report.items.filter(item => item.bin !== pending?.bin && item.version)
        const first = remaining[0]
        try {
          // Recheck in the serialized save so a newer user choice wins.
          if (first) await preferences.choose(first.bin, () =>
            pending === removed && !remaining.some(item => item.bin === preferences.confirmed()))
          if (pending === removed) removed = undefined
        } catch (error) {
          if (current()) fail(error)
        }
      }
      return report
    },
    confirmedSelection: preferences.confirmed,
    fail
  }
}

function bindings(module: string, name: string, client: TableClient, current: () => boolean,
  preferences: VersionPreferencesStore, list: InstallationsController<Installation>) {
  const verified = (bin: string) => list.installations().some((item) => item.bin === bin)
  const select = async (bin: string, allowed = () => true) => {
    await preferences.choose(bin, path => allowed() && verified(path))
    if (current()) list.selected.set(verified(preferences.confirmed()) ? preferences.confirmed() : "")
  }
  const provider: ServiceManagerProvider<Installation> = {
    name,
    moduleId: module,
    installations: list.installations,
    issues: list.issues,
    staleInstallations: list.staleInstallations,
    scanError: list.scanError,
    selected: list.selected,
    selectVersion: (bin) => { void select(bin).catch(error => { if (current()) fail(error) }) },
    openInstallation: client.openInstallation,
    fetching: list.fetching,
    scan: list.scan,
    environment: true,
    aliases: true,
    notes: { get: preferences.note, save: preferences.saveNote },
    directories: {
      get: preferences.directories,
      choose: client.chooseScanDirectory,
      load: () => preferences.load(),
      save: preferences.saveDirectories,
      refresh: async () => current() && list.refreshAfterChange(),
    },
  }
  return { select, provider }
}

export function installationTable(module: string, name: string, client: TableClient, current: () => boolean) {
  const source = discovery(module, client, current)
  const list = new InstallationsController<Installation>(source, current)
  return { list, forgetRemoved: source.forgetRemoved, ...bindings(module, name, client, current, source.preferences, list) }
}

type ServiceClient = TableClient & Pick<ModuleClient, "control" | "status" | "startVersion" | "stopVersion" | "restartSaved" | "check">
export function serviceInstallationTable(module: string, name: string, client: ServiceClient, current: () => boolean,
  options?: { switchVersion?: (bin: string) => Promise<Service>; bindRowStop?: boolean; selectFirst?: boolean }) {
  const source = discovery(module, client, current, options?.selectFirst)
  const list = new InstalledController<Installation>({
    ...source,
    status: client.status,
    control: async (action, bin) => {
      const previous = source.confirmedSelection()
      if (action === "start" && bin !== previous) {
        if (options?.switchVersion && list.running()) {
          const state = await options.switchVersion(bin)
          if (state.state === "running" && state.bin === bin) {
            try {
              await select(bin, () => source.confirmedSelection() === previous)
            } catch (error) {
              if (current()) fail(error)
            }
          }
          return state
        }
        await select(bin)
        if (!current() || source.confirmedSelection() !== bin) throw new Error(t("notSelected"))
      }
      return client.control(action, bin)
    },
    startVersion: client.startVersion, stopVersion: client.stopVersion,
    restartSaved: client.restartSaved,
    check: { run: client.check, checked: output => notify("checkOk", output) }
  }, current)
  const { select, provider } = bindings(module, name, client, current, source.preferences, list)
  provider.service = {
    status: () => {
      const owner = list.service()
      // A replaced program no longer owns the running PID. Only the footer can stop it.
      return options?.bindRowStop && owner?.state === "running" && owner.error ? { ...owner, bin: null } : owner
    },
    busy: list.serviceBusy,
    run: (action, bin) => list.serviceAction(action, bin, !!options?.bindRowStop && action === "stop" && !!bin),
    canSwitchVersion: !!options?.switchVersion }
  return { list, provider, reloadPreferences: () => source.preferences.load(true), forgetRemoved: source.forgetRemoved }
}
