import { cleanup, computed, platform, signal, untracked, type Signal } from "nsh"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { newProject, type ProjectStore } from "../../components/LanguageProjects/ProjectStore"
import { saveEnvironment } from "../../components/LanguageProjects/Environment"
import { notify } from "../../core/Notification"
import { projectLabel as tr } from "./ProjectMessages"
import type { Dependency, FlutterSettings, FlutterTemplate, LanguageProject, Operations, Outdated, PlatformFiles, PubEntry } from "./Wire"

export interface ProjectContext {
  client: ModuleClient<Installation, Operations>
  current(): boolean
  scan(): Promise<boolean>
  installations(): Installation[]
  pending: Signal<boolean>
  dirty: Signal<boolean>
  created(): void
}

const emptyFiles = (): PlatformFiles => ({ android: "", ios: "", web: "", windows: "", linux: "", macos: "" })
const filled = (files: PlatformFiles) => Object.fromEntries(Object.entries(files).filter(([, value]) => value))
type PackageRow = Dependency & { id: number; versions: string[] }
const message = (e: unknown) => e instanceof Error ? e.message : String(e)

// A drawer owns its query results and selected files. Once submitted the module
// owns both the SDK command and the independent ProjectStore registration.
export function projectState(ctx: ProjectContext, store: ProjectStore, id: string, close: () => void) {
  const creatingOnWindows = !id && platform.os === "windows"
  // Read the opening revision once. A later commit must not remount this
  // drawer while its submission is completing.
  const original = untracked(() => store.snapshot())
  const saved = original?.items.find(row => row.id === id)
  const editing = !!id, projectDir = saved?.path ?? ""
  const revision = signal("")
  const name = signal(""), org = signal("com.example"), directory = signal("")
  // EditProject.vue chooses the SDK only for Apply. Opening and refreshing
  // the project use automatic discovery, independent of its saved binding.
  const template = signal<FlutterTemplate>("app")
  const bin = signal(platform.os === "macos" ? "" : saved?.binBin ?? "")
  const add = signal(true), check = signal(true)
  const packageNames = signal({ android: "", ios: "", web: "", desktop: "" })
  const firebaseFiles = signal(emptyFiles()), appIcons = signal(emptyFiles())
  const dependencies = signal<PackageRow[]>([]), outdated = signal<Outdated[]>([])
  const query = signal(""), results = signal<PubEntry[]>([])
  const loading = signal(false), choosing = signal(false), searching = signal(false)
  const output = signal(""), error = signal(""), invalid = signal("")
  const preview = signal(false), composing = signal(false), selecting = signal(false)
  const registration = signal<LanguageProject | undefined>(undefined)
  const locked = () => ctx.pending() || choosing() || loading() || !!registration()
  const live = () => active && ctx.current()
  let active = true, sequence = 0, warned = false
  cleanup(() => { active = false; ctx.dirty.set(false) })
  const change = () => ctx.dirty.set(true)
  const setName = (value: string) => {
    name.set(value.trim().replace(/[^a-z0-9_]/gi, "_").toLowerCase())
    invalid.set("")
    change()
  }
  const options = computed(() => [
    { value: "default", title: tr("noVersionUsePath") },
    ...ctx.installations().map(row => ({ value: row.bin, title: "Flutter " + row.version + "  —  " + row.bin })),
  ])
  async function choose(target?: Signal<PlatformFiles>, key?: keyof PlatformFiles) {
    if (locked()) return
    choosing.set(true)
    try {
      const path = await (target ? FlyEnv.chooseProjectLaunchFile(true) : FlyEnv.chooseProjectDirectory(true))
      if (!live() || !path) return
      if (target && key) target.update(prev => ({ ...prev, [key]: path }))
      else directory.set(path)
      change()
    } catch (e) {
      if (live()) error.set(message(e))
    } finally { choosing.set(false) }
  }
  async function load() {
    if (!editing || locked()) return
    if (!projectDir) { error.set(tr("stale")); return }
    loading.set(true)
    error.set("")
    try {
      const data = await ctx.client.specific("readProjectConfig", {
        projectDir, checkOutdated: true, flutterBin: platform.os === "macos" ? "" : bin(),
      })
      if (!live()) return
      // Refresh installed packages must not silently accept other changed files.
      if (revision() && revision() !== data.revision) throw new Error(tr("stale"))
      if (!revision()) {
        revision.set(data.revision)
        name.set(data.projectName)
        org.set(data.orgName || "com.example")
        packageNames.set(data.packageNames)
      }
      dependencies.set(data.dependencies.map(dep => ({ ...dep, id: ++sequence, versions: [dep.version].filter(Boolean) })))
      outdated.set(data.outdated)
    } catch (e) {
      if (live()) error.set(message(e))
    } finally { loading.set(false) }
  }
  async function search() {
    const term = query().trim()
    if (!term || searching() || locked()) return
    searching.set(true)
    error.set("")
    try {
      const data = await ctx.client.specific("pubDevSearch", { query: term })
      if (live() && query().trim() === term) results.set(data.results)
    } catch (e) {
      if (live() && query().trim() === term) { results.set([]); error.set(message(e)) }
    } finally { searching.set(false) }
  }
  function update(row: number, patch: Partial<Dependency>) {
    dependencies.update(items => items.map(dep => row === dep.id ? { ...dep, ...patch } : dep))
    change()
  }
  async function include(pkg: PubEntry, isDev: boolean) {
    if (locked() || dependencies().some(dep => dep.name === pkg.name && dep.isDev === isDev)) return
    const row = ++sequence
    dependencies.update(items => [...items, { id: row, name: pkg.name, isDev,
      version: pkg.latest || "any", versions: pkg.latest ? [pkg.latest] : [] }])
    change()
    try {
      const data = await ctx.client.specific("pubPackageVersions", { package: pkg.name })
      if (live() && data.versions.length)
        dependencies.update(items => items.map(dep => row === dep.id ? { ...dep, versions: data.versions } : dep))
    } catch (e) {
      if (live() && !locked() && dependencies().some(d => d.id === row)) error.set(message(e))
    }
  }
  function remove(row: number) {
    dependencies.update(items => items.filter(dep => dep.id !== row))
    change()
  }
  const settings = (): FlutterSettings => ({
    projectName: name(), orgName: org().trim(), packageNames: packageNames(),
    dependencies: dependencies().map(({ name, version, isDev }) => ({ name, version, isDev })),
    firebaseFiles: firebaseFiles(), appIcons: appIcons(),
  })
  function json() {
    const data = settings()
    return JSON.stringify({
      projectPath: projectDir, projectName: data.projectName, orgName: data.orgName, flutterBin: bin(),
      packageNames: data.packageNames, dependencies: data.dependencies, checkOutdated: check(),
      firebaseFiles: filled(data.firebaseFiles), appIcons: filled(data.appIcons),
    }, null, 2)
  }
  function disabled() {
    return ctx.pending() || choosing() || loading() || store.busy() || composing() ||
      (!registration() && (editing ? !revision() : !name() || !directory()))
  }
  const sameSdk = (a: LanguageProject, b: LanguageProject) =>
    a.binBin === b.binBin && a.binVersion === b.binVersion && a.binPath === b.binPath
  async function persist(item: LanguageProject, retry: boolean) {
    if (retry && !await store.load(true)) throw new Error(store.error() || tr("registrationFailed"))
    const snapshot = retry ? store.snapshot() : original
    if (!snapshot) throw new Error(tr("registrationFailed"))
    const fresh = snapshot.items.find(row => editing ? row.id === item.id : row.path === item.path)
    if (!editing && fresh) {
      if (sameSdk(fresh, item)) return
      throw new Error(tr("stale"))
    }
    if (editing) {
      if (!saved || !fresh || fresh.path !== saved.path) throw new Error(tr("stale"))
      if (!sameSdk(fresh, saved)) {
        if (sameSdk(fresh, item)) return
        throw new Error(tr("stale"))
      }
      // A different field or an unrelated row may have changed since opening.
      item = { ...fresh, binBin: item.binBin, binVersion: item.binVersion, binPath: item.binPath }
    }
    const registered = creatingOnWindows
      ? await store.registerCreated(async () => {
          const result = await saveEnvironment(
            { revision: snapshot.revision, project: item, fullEdit: true },
            request => ctx.client.specific("registerCreatedProject", request), ctx.current,
          )
          if (ctx.current() && result?.environmentError)
            notify("languageProjects.environmentWriteFailed", result.environmentError, true)
          return result
        })
      : await store.save(snapshot.revision, item, true)
    if (!registered) throw new Error(store.error() || tr("registrationFailed"))
  }
  async function submit() {
    if (disabled() || !live()) return
    if (!editing && !/^[a-z][a-z0-9_]*$/.test(name())) {
      invalid.set(tr(name() ? "projectNameRule" : "projectNameRequired"))
      return
    }
    const selected = ctx.installations().find(row => row.bin === bin())
    const args = { settings: settings(), checkOutdated: check(), flutterBin: bin() }
    const register = editing || add(), retry = !!registration()
    ctx.pending.set(true)
    error.set("")
    try {
      if (!registration()) {
        output.set(editing ? tr("applyingSettings") + "...\n" :
          tr("creatingProject") + ' "' + name() + '"…\n' + "─".repeat(48) + "\n")
        const result = editing
          ? await ctx.client.specific("applyProjectConfig", { ...args, projectDir, revision: revision() })
          : await ctx.client.specific("createFlutterProject", { ...args, template: template(), parentDir: directory() })
        if (!ctx.current()) return
        if (creatingOnWindows) notify("flutterProject.projectCreated")
        output.update(before => before + result.output + "\n" + result.logs.join("\n"))
        outdated.set(result.outdated)
        warned = result.warnings.length > 0
        if (warned) {
          const details = tr("warnings") + ":\n- " + result.warnings.join("\n- ")
          output.update(before => before + "\n" + details)
          notify(undefined, details, true)
        }
        if (register) registration.set({
          ...(saved ?? { ...newProject(), path: result.projectPath, comment: args.settings.projectName, isService: false }),
          binBin: args.flutterBin, binVersion: selected?.version ?? "", binPath: selected?.installDir ?? "",
        })
      }
      const item = registration()
      if (item) {
        try { await persist(item, retry) }
        catch (e) {
          const details = message(e)
          throw new Error(details === tr("registrationFailed") ? details : tr("registrationFailed") + " " + details)
        }
        registration.set(undefined)
      }
      if (!ctx.current()) return
      if (!editing) ctx.created()
      if (!creatingOnWindows && !store.snapshot()?.environmentError && !warned)
        notify("flutterProject." + (editing ? "saveSuccess" : "projectCreated"))
      if (live()) close()
    } catch (e) {
      if (live()) { error.set(message(e)); output.update(before => before + "\n" + message(e)) }
      else if (ctx.current()) notify(undefined, message(e), true)
    } finally { ctx.pending.set(false) }
  }
  void ctx.scan().catch(e => { if (live()) error.set(message(e)) })
  if (editing) void load()
  return { editing, projectDir, revision, name, setName, org, directory, template, bin, add, check, packageNames,
    firebaseFiles, appIcons, dependencies, outdated, query, results, loading, searching, output, error, invalid,
    preview, composing, selecting, registration, locked, change, options, choose, load, search, update, include, remove,
    json, disabled, submit, pending: ctx.pending, canClose: () => !ctx.pending() && !choosing() && !composing() && !selecting() && !preview() }
}

export type ProjectState = ReturnType<typeof projectState>
