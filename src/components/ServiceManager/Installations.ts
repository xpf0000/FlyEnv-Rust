import { signal } from "nsh"
import { request, type Installation, type Service, type VersionPreferenceChange } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { InstalledController, InstallationsController } from "../../core/Module/ModuleInstalledItem"
import { invalidateVersionPreferences, sameScanDirectories, VersionPreferencesStore, type VersionPreferences } from "../../core/Module/VersionPreferences"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"
import type { ServiceManagerProvider } from "./Provider"

type TableClient = Pick<ModuleClient, "scanReport" | "chooseScanDirectory" | "openInstallation">

function versionStore(module: string, current: () => boolean) {
  return new VersionPreferencesStore(
    module,
    {
      read: () => request<VersionPreferences>(module + "Preferences.get"),
      save: (value, expected) => request<VersionPreferences>(
        module + "Preferences.saveChecked", { value, expected } satisfies VersionPreferenceChange),
    },
    current,
  )
}

// A dependent panel may be the first consumer of a lazy runtime module.
export async function resolveInstalledRuntime(module: string, client: Pick<TableClient, "scanReport">,
  current: () => boolean, visible: () => boolean, changed: () => void) {
  const preferences = versionStore(module, current)
  await preferences.load()
  const selected = preferences.confirmed()
  if (!current() || (!visible() && !selected)) return false
  const dirs = preferences.directories()
  const report = await client.scanReport(dirs, true)
  if (!current()) return false
  if (report.error) throw report.error
  const valid = report.items.filter(item => item.bin && item.version)
  const matches = (bin: string) => valid.some(item => item.bin === bin)
  if (matches(selected)) return true
  if (!visible() || !valid.length) return false
  let saving = false
  await preferences.choose(valid[0].bin, (_, profile) => {
    saving = visible() && profile.selected === selected && sameScanDirectories(profile.dirs, dirs)
    return saving
  })
  // A committed save outlives the button that requested it.
  if (saving) {
    invalidateVersionPreferences(module)
    changed()
  }
  return current() && sameScanDirectories(preferences.directories(), dirs) && matches(preferences.confirmed())
}

function discovery(module: string, client: TableClient, current: () => boolean, selectFirst = false) {
  const preferences = versionStore(module, current)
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
      const dirs = [...preferences.directories()]
      const selected = preferences.confirmed()
      const report = await client.scanReport(dirs, force)
      if ((pending || selectFirst) && pending === removed && current() && !report.error) {
        const remaining = report.items.filter(item => item.bin !== pending?.bin && item.version)
        const first = remaining[0]
        try {
          if (first) await preferences.choose(first.bin, (_, profile) =>
            pending === removed && profile.selected === selected && sameScanDirectories(profile.dirs, dirs) &&
            !remaining.some(item => item.bin === profile.selected))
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
  const select = async (bin: string, allowed: (profile: VersionPreferences) => boolean = () => true) => {
    await preferences.choose(bin, (path, profile) => allowed(profile) && verified(path))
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
      load: () => preferences.load(true),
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
  options?: { retryRestart?: boolean; switchVersion?: (bin: string) => Promise<Service>; bindRowStop?: boolean; selectFirst?: boolean; onError?: (error: unknown) => void }) {
  const source = discovery(module, client, current, options?.selectFirst)
  const reported = signal("")
  const onError = options?.onError
  const list = new InstalledController<Installation>({
    ...source,
    fail: onError ? (error: unknown) => {
      reported.set(error instanceof Error ? error.message : String(error))
      onError(error)
    } : source.fail,
    status: client.status,
    control: async (action, bin) => {
      reported.set("")
      const previous = source.confirmedSelection()
      if (action === "start" && bin !== previous) {
        if (options?.switchVersion && list.running()) {
          const state = await options.switchVersion(bin)
          if (state.state === "running" && state.bin === bin) {
            try {
              await select(bin, profile => profile.selected === previous)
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
    retryRestart: options?.retryRestart, restartSaved: client.restartSaved,
    check: { run: client.check, checked: output => notify("checkOk", output) }
  }, current)
  const { select, provider } = bindings(module, name, client, current, source.preferences, list)
  provider.service = {
    status: () => {
      const owner = list.service()
      // Keep unreported failures (e.g. a later unexpected process exit) visible.
      if (owner?.error && owner.error === reported()) return { ...owner, error: null }
      // A replaced program no longer owns the running PID. Only the footer can stop it.
      return options?.bindRowStop && owner?.state === "running" && owner.error ? { ...owner, bin: null } : owner
    },
    busy: list.serviceBusy,
    run: (action, bin) => list.serviceAction(action, bin, !!options?.bindRowStop && action === "stop" && !!bin),
    canSwitchVersion: !!options?.switchVersion }
  return { list, provider, reloadPreferences: () => source.preferences.load(true), forgetRemoved: source.forgetRemoved }
}
