import { signal } from "nsh"
import { request, type Installation, type Service, type VersionPreferenceChange } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { InstalledController, InstallationsController } from "../../core/Module/ModuleInstalledItem"
import { invalidateVersionPreferences, sameScanDirectories, VersionPreferencesStore, type NoteIdentity, type VersionPreferences } from "../../core/Module/VersionPreferences"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"
import type { ServiceManagerProvider } from "./Provider"

type TableClient = Pick<ModuleClient, "scanReport" | "chooseScanDirectory" | "openInstallation">

function versionStore(module: string, current: () => boolean, versioned = false) {
  return new VersionPreferencesStore(
    module,
    {
      read: () => request<VersionPreferences>(module + "Preferences.get"),
      save: (value, expected) => request<VersionPreferences>(
        module + "Preferences.saveChecked", { value, expected } satisfies VersionPreferenceChange),
    },
    current, versioned,
  )
}

// A dependent panel may be the first consumer of a lazy runtime module.
export async function resolveInstalledRuntime(module: string, client: Pick<TableClient, "scanReport">,
  current: () => boolean, visible: () => boolean, changed: () => void) {
  const preferences = versionStore(module, current)
  await preferences.load()
  if (!current() || (!visible() && !preferences.confirmed())) return false
  const dirs = preferences.directories()
  const report = await client.scanReport(dirs, true)
  if (!current()) return false
  if (report.error) throw report.error
  const valid = report.items.filter(item => item.bin && item.version)
  const matches = (bin: string) => valid.some(item => item.bin === bin)
  await preferences.load(true)
  if (!current() || !sameScanDirectories(preferences.directories(), dirs)) return false
  const selected = preferences.confirmed()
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

type SelectionOptions = {
  selectFirst?: boolean
  versioned?: boolean
  versionedNotes?: boolean
  catalogSelection?: boolean
  onSelectionLoaded?: (bin: string) => void
  onScanned?: () => Promise<void>
}
function discovery(module: string, client: TableClient, current: () => boolean,
  { selectFirst, versioned, versionedNotes = versioned, catalogSelection, onSelectionLoaded, onScanned }: SelectionOptions) {
  const preferences = versionStore(module, current, versionedNotes)
  let preserving = 0
  let fallback = ""
  let removed: { bin: string } | undefined
  return {
    preferences,
    // A package refresh can join an earlier scan and also enqueue one new
    // scan. Preserve preferences across both, including overlapping requests.
    preserve: async (refresh: () => Promise<boolean>) => {
      preserving++
      try { return await refresh() } finally { preserving-- }
    },
    forgetRemoved: async (bin: string, row?: NoteIdentity) => {
      try {
        await preferences.forgetRemoved(bin, row)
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
      const report = await client.scanReport(dirs, force)
      if (onScanned && current() && !report.error && sameScanDirectories(preferences.directories(), dirs)) {
        await onScanned()
      }
      // Some Electron selections contain only a directory and a version.
      // The provider can resolve the exact executable once it has a catalog.
      if (catalogSelection && current() && !report.error && report.items.length) {
        await preferences.load(true)
      }
      const selected = preferences.confirmed()
      // AppModuleSetup.checkVersion reads the stored choice. Auto-selecting
      // the first scanned row must not retroactively switch an open page.
      if (current()) onSelectionLoaded?.(selected)
      fallback = ""
      if (!preserving && (pending || selectFirst) && pending === removed && current() && !report.error && sameScanDirectories(preferences.directories(), dirs)) {
        const remaining = report.items.filter(item => item.bin !== pending?.bin && item.version)
        const first = remaining[0]
        try {
          if (first && versioned && selected && !remaining.some(item => item.bin === selected)) {
            // Keep a temporarily missing explicit preference for when the
            // volume returns. The visible list still has a valid current row.
            fallback = first.bin
          } else if (first && (!versioned || !selected)) {
            await preferences.choose(first.bin, (_, profile) =>
              !preserving && pending === removed && profile.selected === selected && sameScanDirectories(profile.dirs, dirs) &&
              !remaining.some(item => item.bin === profile.selected))
          }
          if (pending === removed) removed = undefined
        } catch (error) {
          if (current()) fail(error)
        }
      }
      return report
    },
    confirmedSelection: () => fallback || preferences.confirmed(),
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

export function installationTable(module: string, name: string, client: TableClient, current: () => boolean,
  options?: { versioned?: boolean; catalogSelection?: boolean; showHidden?: boolean; originalNoteVersion?: (version: string) => string | undefined }) {
  const source = discovery(module, client, current, { ...options, selectFirst: options?.versioned })
  source.preferences.originalNoteVersion = options?.originalNoteVersion
  const list = new InstallationsController<Installation>(source, current)
  const table = bindings(module, name, client, current, source.preferences, list)
  if (options?.showHidden && table.provider.directories) {
    table.provider.directories.choose = () => client.chooseScanDirectory(true)
  }
  return {
    list, forgetRemoved: source.forgetRemoved,
    refreshPreservingPreferences: () => source.preserve(list.refreshAfterChange),
    ...table,
  }
}

type ServiceClient = TableClient & Pick<ModuleClient, "control" | "status" | "startVersion" | "stopVersion" | "restartSaved" | "check">
export function serviceInstallationTable(module: string, name: string, client: ServiceClient, current: () => boolean,
  options?: Omit<SelectionOptions, "versioned"> & {
    retryRestart?: boolean
    restartEachSave?: boolean
    showHidden?: boolean
    selectAfterStop?: boolean
    switchVersion?: (bin: string, interactive?: boolean) => Promise<Service>
    bindRowStop?: boolean
    onError?: (error: unknown) => void
  }) {
  const source = discovery(module, client, current, options ?? {})
  const onError = options?.onError
  const reported = signal<{ message: string; generation?: number; interim: Service | null } | null>(null)
  const list: InstalledController<Installation> = new InstalledController<Installation>({
    ...source,
    fail: onError ?? source.fail,
    serviceErrorReported: onError ? (error, response) => {
      const message = error instanceof Error ? error.message : String(error)
      const owner = list.service()
      // The first poll may only have the exit code. The rejected command
      // can include the rest of the diagnostic after collecting stderr.
      const interim = owner?.error && (message === owner.error ||
        (owner.state === "error" && message.startsWith(owner.error + "\n"))) ? owner : null
      reported.set({ message, interim, generation: response?.generation })
    } : undefined,
    status: onError ? async () => {
      // A rejected command returns no Service. Bind its notice to the first
      // subsequent status so the same text in a later generation stays visible.
      const notice = reported()
      const state = await client.status()
      if (notice && notice === reported() && notice.generation === undefined && !list.serviceRequestPending()) {
        reported.set(state.error === notice.message ? { ...notice, generation: state.generation } : null)
      }
      return state
    } : client.status,
    control: async (action, bin, interactive) => {
      reported.set(null)
      const previous = source.confirmedSelection()
      if (action === "start" && bin !== previous) {
        if (options?.switchVersion && list.running()) {
          // A rejected preflight or successful recovery still owns the old
          // process. Only adopt a failed start once its predecessor is gone.
          const remember = async (state: Service) => {
            const stopped = !state.pid && (state.state === "stopped" || state.state === "error")
            if ((state.state === "running" && state.bin === bin) || (options.selectAfterStop && stopped)) {
              try {
                await select(bin, profile => profile.selected === previous)
              } catch (error) {
                if (current()) fail(error)
              }
            }
          }
          try {
            const state = await options.switchVersion(bin, interactive)
            await remember(state)
            return state
          } catch (error) {
            if (options.selectAfterStop && current()) {
              const state = await client.status().catch(() => undefined)
              if (state && current()) await remember(state)
            }
            throw error
          }
        }
        await select(bin)
        if (!current() || source.confirmedSelection() !== bin) throw new Error(t("notSelected"))
      }
      return client.control(action, bin, interactive)
    },
    startVersion: client.startVersion, stopVersion: client.stopVersion,
    retryRestart: options?.retryRestart, restartEachSave: options?.restartEachSave, restartSaved: client.restartSaved,
    check: { run: client.check, checked: output => notify("checkOk", output) }
  }, current)
  const { select, provider } = bindings(module, name, client, current, source.preferences, list)
  if (options?.showHidden && provider.directories) {
    provider.directories.choose = () => client.chooseScanDirectory(true)
  }
  provider.service = {
    status: () => {
      const owner = list.service()
      if (!owner?.error) return owner
      // A replaced program no longer owns the running PID. Only the footer can stop it.
      const visible = options?.bindRowStop && owner.state === "running" ? { ...owner, bin: null } : owner
      const notice = reported()
      const pending = onError && owner.state === "error" && list.serviceRequestPending()
      const shown = notice && (notice.interim === owner ||
        (notice.generation === owner.generation && notice.message === owner.error))
      return pending || shown ? { ...visible, error: null } : visible
    },
    busy: list.serviceBusy,
    run: (action, bin) => list.serviceAction(action, bin, !!options?.bindRowStop && action === "stop" && !!bin),
    canSwitchVersion: !!options?.switchVersion }
  return {
    list, provider, savedSelection: source.preferences.confirmed,
    reloadPreferences: () => source.preferences.load(true), forgetRemoved: source.forgetRemoved,
  }
}
