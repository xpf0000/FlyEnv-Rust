import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { fixtureRoot, templates } from "./bun-deno-profiles.mjs"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { AppModuleSetup } from "./src/render/core/Module"
export { dialog, nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
export const SetupStore = () => ({ isActive: false })
export const SdkmanSetup = {}
export const BrewSetup = {}
export const MacPortsSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { record.catalogs.push("brew") } }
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
if (flag !== "numa") throw Error("Unknown Numa visual module")
const versions = ["0.25.4", "0.24.1", "0.23.1", "0.22.1", "0.21.0"]
const record = window.numaProbe = {
  empty, requests: [], closed: [], opens: [], copied: [], fileReads: [], fileChecks: [],
  watchStarted: [], watchClosed: [], catalogs: [], serviceActions: [],
}
const appPath = fixtureRoot + "/app/" + flag
const root = fixtureRoot + "/server/" + flag
const executable = "numa"
const installed = reactive((empty ? [] : [versions[0], versions[1]]).map((version, index) => {
  const path = (index ? fixtureRoot + "/existing/" + flag : appPath) + "/" + version
  return { path, version, bin: path + "/" + executable, enable: true, run: false, running: false, typeFlag: flag }
}))

function onlineCatalog() {
  return versions.map((version, i) => {
    const asset = "numa-macos-aarch64.tar.gz"
    const url = "https://github.com/razvandimescu/numa/releases/download/v" + version + "/" + asset
    return { version, url, name: "Numa-" + version, installed: !empty && !i,
      downloaded: !empty && !i, fetchCommand: () => url, copyCommand: () => record.copied.push(url) }
  })
}

const readonly = () => { throw Error("Operation outside read-only Numa visual capture") }
const state = reactive({
  installed, staticFetching: false, isService: true, installedFetched: true, static: onlineCatalog(),
  fetchStatic() { record.catalogs.push("static"); this.static = onlineCatalog() },
  brewFetching: false, brew: [{name: "numa", version: versions[0], installed: false}],
  async fetchBrew() { record.catalogs.push("brew-refresh"); return true },
  fetchPort: readonly, fetchSdkman: readonly,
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
  isInEnv: row => row?.bin === installed[1]?.bin,
  isInAppEnv: row => row?.bin === installed[0]?.bin }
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
  currentVersion: ref(installed[0]), resetData: readonly, showCustomDir: readonly,
  serviceDo(name, row) {
    record.serviceActions.push([row.version, name])
    row.run = name !== "stop"
  },
})

export const AppServiceModule = {}
export const AsideSetup = () => ({
  currentPage: ref("/numa"), showItem: ref(true), serviceFetching: ref(false),
  serviceRunning: computed(() => !!installed[0]?.run), serviceDisabled: ref(empty),
  serviceDisabledTooltip: ref(""), groupDo: readonly, switchChange: readonly, nav: readonly, stopNav: readonly,
})
const configPath = root + "/numa.toml"
const files = new Map()
const lang = query.get("lang")
const template = fixtureRoot + "/static/tmpl/" + (lang === "zh" ? "numa.zh.toml" : "numa.toml")
files.set(template, templates[lang])
if (!empty) files.set(root + "/numa-" + installed[0].version + "-start-error.log",
  "Numa visual fixture: address already in use\n")
record.setPort = port => files.set(configPath, "[server]\napi_port = " + port + "\n")
record.removeConfig = () => files.delete(configPath)

export const fs = {
  async existsSync(name) {
    record.fileChecks.push(name)
    return files.has(name)
  },
  async readFile(name) {
    if (name !== template && !name.startsWith(root + "/")) throw Error("Outside fixture file scope")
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
    if (channel !== "app-fork:numa" || method !== "initConfig" || args.length)
      throw Error("Unexpected Numa IPC " + [channel, method].join(" "))
    const id = "fixture-" + (++sequence)
    record.requests.push({ id, channel, method })
    return { then(done) {
      const config = templates[lang].replaceAll("#FLYENV_DATA_DIR#", root + "/data")
      files.set(configPath, config)
      files.set(root + "/numa.default.toml", config)
      queueMicrotask(() => done(id, { code: 0, data: configPath }))
      return { catch() {} }
    } }
  },
  push: readonly, inspect: readonly, remove: readonly,
}
