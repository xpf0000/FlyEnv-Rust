import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import localForage from "localforage"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { fixtureRoot, environmentTemplate } from "./bun-deno-profiles.mjs"
import { RustfsSetup } from "./src/render/components/Rustfs/setup"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { AppModuleSetup } from "./src/render/core/Module"
export { nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
export const SetupStore = () => ({ isActive: false })
export const SdkmanSetup = {}
export const BrewSetup = {}
export const MacPortsSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { throw Error("Homebrew is outside RustFS visual capture") } }
export function VueExtend(component, data) {
  return createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
}
const packs = import.meta.glob("./src/lang/{en,zh}/{util,service,versionmanager,rustfs,conf}.json", {
  eager: true, import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}

const query = new URLSearchParams(location.search)
const flag = query.get("module")
const empty = query.get("empty") === "1"
if (flag !== "rustfs") throw Error("Unknown RustFS visual module")
const versions = ["1.1.0-preview.1", "1.0.7"]
const record = window.rustfsProbe = {
  empty, requests: [], closed: [], opens: [], copied: [], fileReads: [], fileChecks: [],
  watchStarted: [], watchClosed: [], catalogs: [], serviceActions: [], chooser: [], saves: [],
}
const appPath = fixtureRoot + "/app/" + flag
const root = fixtureRoot + "/server/" + flag
const executable = "rustfs"
const installed = reactive((empty ? [] : [versions[1], versions[0]]).map((assetVersion, index) => {
  const path = (index ? fixtureRoot + "/existing/" + flag : appPath) + "/" + assetVersion
  const version = assetVersion
  return { path, version, bin: path + "/" + executable, enable: true, run: false, running: false, typeFlag: flag }
}))

function onlineCatalog() {
  return versions.map(version => {
    const asset = "rustfs-macos-aarch64-latest.zip"
    const url = "https://github.com/rustfs/rustfs/releases/download/" + version + "/" + asset
    return { version, url, name: "RustFS-" + version, installed: !empty && version === installed[0].version,
      downloaded: !empty && version === installed[0].version, fetchCommand: () => url, copyCommand: () => record.copied.push(url) }
  })
}

const readonly = () => { throw Error("Operation outside read-only RustFS visual capture") }
const state = reactive({
  installed, staticFetching: false, isService: true, installedFetched: true, static: onlineCatalog(),
  fetchStatic() { record.catalogs.push("static"); this.static = onlineCatalog() },
  fetchBrew: readonly, fetchPort: readonly, fetchSdkman: readonly,
})
const app = baseStore()
app.envIndex = 1
app.config.setup.alias = {}
app.config.server[flag] = reactive({ current: installed[0] })
export const AppStore = () => app
export const BrewStore = () => ({
  LibUse: storeSources, module(requested) {
    if (requested !== flag) throw Error("Unexpected module request: " + requested)
    return state
  },
  currentVersion: () => app.config.server[flag].current,
})
const storeSources = reactive({})
export const ServiceActionStore = { pathSeting: {}, allPath: [],
  isInEnv: row => row?.bin === installed[1]?.bin, isInAppEnv: row => row?.bin === installed[0]?.bin }
export const installedVersionNote = row => row?.bin === installed[0]?.bin ? "Local" : ""
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = readonly
export const homebrewDelete = readonly
export const versionDelete = readonly
export const staticVersionDel = readonly
export const AsyncComponentShow = readonly
export const clipboard = { writeText(text) { record.copied.push(text) } }
export const Setup = () => ({
  fetching: ref(false), appStore: app, versions: computed(() => installed),
  versionRunning: computed(() => installed.some(row => row.running)),
  editingNoteKey: ref(undefined), editingNoteValue: ref(""),
  noteKey: installedVersionNoteKey, getNote: installedVersionNote,
  isInEnv: ServiceActionStore.isInEnv, isInAppEnv: ServiceActionStore.isInAppEnv,
  currentVersion: computed(() => app.config.server[flag].current), resetData: readonly, showCustomDir: readonly,
  serviceDo(name, row) {
    record.serviceActions.push([row.version, name])
    row.run = name !== "stop"
  },
})

const configPath = root + "/rustfs.conf"
const files = new Map()
if (!empty) {
  files.set(root + "/rustfs-" + installed[0].version + "-start-out.log",
    "RustFS visual fixture: S3 listening on 127.0.0.1:9000\n")
}
const choices = []
record.offerChoice = path => choices.push(path)
record.directory = bin => RustfsSetup.dir[bin]
record.savedDirectories = () => localForage.getItem("flyenv-rustfs-storage-dir")
record.select = index => {
  app.config.server[flag].current = installed[index]
}
record.seedConfig = () => files.set(configPath, environmentTemplate)
record.setConfig = text => files.set(configPath, text)
record.config = () => files.get(configPath)
record.setErrorLog = text => files.set(root + "/rustfs-" + installed[0].version + "-start-error.log", text)
record.first = installed[0]?.bin
record.second = installed[1]?.bin
export const dialog = {
  async showOpenDialog(options) {
    if (!choices.length) throw Error("RustFS fixture chooser used without pre-arranged reply")
    const choice = choices.shift()
    record.chooser.push({ properties: options.properties, chosen: choice })
    return choice ? { canceled: false, filePaths: [choice] } : { canceled: true, filePaths: [] }
  },
}
export const fs = {
  async existsSync(name) {
    record.fileChecks.push(name)
    return files.has(name)
  },
  async readFile(name) {
    if (!name.startsWith(root + "/")) throw Error("Outside fixture file scope")
    record.fileReads.push(name)
    return files.get(name) ?? ""
  },
  async writeFile(name, text) {
    if (name !== configPath) throw Error("Unexpected fixture write " + name)
    files.set(name, text)
    record.saves.push(name)
  },
  stat: readonly,
}
export class FileWatcher {
  constructor(name) { this.name = name; record.watchStarted.push(name) }
  close() { record.watchClosed.push(this.name) }
}
export const shell = {
  async openExternal(url) { record.opens.push(url) },
  showItemInFolder(dir) { record.opens.push(dir) },
  async openPath(dir) { record.opens.push(dir) },
}
let sequence = 0
export default {
  off(id) { record.closed.push(id) },
  send(channel, method, ...args) {
    if (channel !== "app-fork:rustfs" || method !== "initConfig" || args.length)
      throw Error("Unexpected RustFS IPC " + [channel, method].join(" "))
    const id = "fixture-" + (++sequence)
    record.requests.push({ id, channel, method })
    return { then(done) {
      if (!files.has(configPath)) files.set(configPath, empty ? "" : environmentTemplate)
      queueMicrotask(() => done(id, { code: 0, data: configPath }))
      return { catch() {} }
    } }
  },
  push: readonly, inspect: readonly, remove: readonly,
}

// Render the actual aside.vue against the same reactive installations as Index.vue.
export const AppServiceModule = {}
export const AsideSetup = () => ({
  showItem: ref(true), currentPage: ref("/rustfs"), serviceFetching: ref(false),
  serviceDisabled: computed(() => !installed.length), serviceDisabledTooltip: ref(""),
  serviceRunning: computed(() => installed.some(row => row.run)),
  nav() {}, groupDo() {}, switchChange() {}, stopNav() {},
})
