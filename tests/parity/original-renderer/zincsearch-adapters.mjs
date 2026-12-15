import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { fixtureRoot, environmentTemplate, sharedWidths } from "./bun-deno-profiles.mjs"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { AppModuleSetup } from "./src/render/core/Module"
export { dialog, nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
export const SetupStore = () => ({ isActive: false })
export const SdkmanSetup = {}
export const BrewSetup = {}
export const MacPortsSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { throw Error("Homebrew is outside ZincSearch visual capture") } }
export function VueExtend(component, data) {
  return createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
}
const packs = import.meta.glob("./src/lang/{en,zh}/{util,service,versionmanager}.json", {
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
if (flag !== "zincsearch") throw Error("Unknown ZincSearch visual module")
const versions = ["1.0.0-beta3", "1.0.0-beta2", "1.0.0-beta1", "0.4.10", "0.4.9"]
const record = window.zincsearchProbe = {
  empty, requests: [], closed: [], opens: [], copied: [], fileReads: [], fileChecks: [],
  watchStarted: [], watchClosed: [], catalogs: [], serviceActions: [],
}
const appPath = fixtureRoot + "/app/" + flag
const root = fixtureRoot + "/server/" + flag
const executable = "zincsearch"
const installedVersions = empty ? [] : sharedWidths ? ["0.4.10"] : [versions[0], "0.4.10"]
const installed = reactive(installedVersions.map((assetVersion, index) => {
  const path = sharedWidths ? "/private/tmp/flyenv-shared-tables-fixture/fixture"
    : (index ? fixtureRoot + "/existing/" + flag : appPath) + "/" + assetVersion
  // The pinned fork captures only the numeric portion of the executable's version line.
  const version = assetVersion.split("-", 1)[0]
  return { path, version, bin: path + "/" + executable, enable: true, run: false, running: false, typeFlag: flag }
}))

function onlineCatalog() {
  return versions.map((version, i) => {
    const asset = "zincsearch_" + version + "_darwin_arm64.tar.gz"
    const url = "https://github.com/zincsearch/zincsearch/releases/download/v" + version + "/" + asset
    return { version, url, name: "ZincSearch-" + version, installed: !empty && !i && !sharedWidths,
      downloaded: !empty && !i && !sharedWidths, fetchCommand: () => url, copyCommand: () => record.copied.push(url) }
  })
}

const readonly = () => { throw Error("Operation outside read-only ZincSearch visual capture") }
const state = reactive({
  installed, staticFetching: false, isService: true, installedFetched: true, static: onlineCatalog(),
  fetchStatic() { record.catalogs.push("static"); this.static = onlineCatalog() },
  fetchBrew: readonly, fetchPort: readonly, fetchSdkman: readonly,
})
const app = baseStore()
app.envIndex = 1
app.config.setup.alias = {}
app.config.server[flag] = { current: installed[0] }
export const AppStore = () => app
export const BrewStore = () => ({
  LibUse: storeSources, module(requested) {
    if (requested !== flag) throw Error("Unexpected module request: " + requested)
    return state
  },
  currentVersion: () => installed[0],
})
const storeSources = reactive({})
export const ServiceActionStore = { pathSeting: {}, allPath: [],
  isInEnv: row => !sharedWidths && row?.bin === installed[1]?.bin,
  isInAppEnv: row => !sharedWidths && row?.bin === installed[0]?.bin }
export const installedVersionNote = row => !sharedWidths && row?.bin === installed[0]?.bin ? "Local" : ""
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
  currentVersion: ref(installed[0]), resetData: readonly, showCustomDir: readonly,
  serviceDo(name, row) {
    record.serviceActions.push([row.version, name])
    row.run = name !== "stop"
  },
})

const configPath = root + "/zincsearch.env"
const files = new Map()
if (!empty) files.set(root + "/zincsearch-" + installed[0].version + "-start-out.log",
  "ZincSearch visual fixture: listening on 127.0.0.1:4080\n")
record.setAddress = (host, port) => {
  files.set(configPath, "# Visual fixture\nZINC_SERVER_ADDRESS='" + host + "'\nZINC_SERVER_PORT=" + port + "\n")
}
record.removeConfig = () => files.delete(configPath)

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
  writeFile: readonly, stat: readonly,
}
export class FileWatcher {
  constructor(name) { this.name = name; record.watchStarted.push(name) }
  close() { record.watchClosed.push(this.name) }
}
export const shell = {
  async openExternal(url) { record.opens.push(url) },
  showItemInFolder(dir) { record.opens.push(dir) },
}
let sequence = 0
export default {
  off(id) { record.closed.push(id) },
  send(channel, method, ...args) {
    if (channel !== "app-fork:zincsearch" || method !== "initConfig" || args.length)
      throw Error("Unexpected ZincSearch IPC " + [channel, method].join(" "))
    const id = "fixture-" + (++sequence)
    record.requests.push({ id, channel, method })
    return { then(done) {
      files.set(configPath, environmentTemplate)
      files.set(configPath + ".default", environmentTemplate)
      queueMicrotask(() => done(id, { code: 0, data: configPath }))
      return { catch() {} }
    } }
  },
  push: readonly, inspect: readonly, remove: readonly,
}
