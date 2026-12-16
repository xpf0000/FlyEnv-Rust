import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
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
const packs = import.meta.glob("./src/lang/{en,zh}/{util,service,versionmanager,ollama,menu}.json", {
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
if (flag !== "ollama") throw Error("Unknown Ollama visual module")
const versions = ["0.13.4", "0.12.1", "0.11.1", "0.10.1", "0.9.0"]
const record = window.ollamaProbe = {
  empty, requests: [], closed: [], opens: [], copied: [], fileReads: [], fileChecks: [],
  watchStarted: [], watchClosed: [], catalogs: [], serviceActions: [],
}
const appPath = fixtureRoot + "/app/" + flag
const root = fixtureRoot + "/server/" + flag
const executable = "ollama"
const installed = reactive((empty ? [] : [versions[0], versions[1]]).map((version, index) => {
  const path = (index ? fixtureRoot + "/existing/" + flag : appPath) + "/" + version
  return { path, version, bin: path + "/" + executable, enable: true, run: false, running: false, typeFlag: flag }
}))

function onlineCatalog() {
  return versions.map((version, i) => {
    const asset = "ollama-darwin.tgz"
    const url = "https://github.com/ollama/ollama/releases/download/v" + version + "/" + asset
    return { version, url, name: "Ollama-" + version, installed: !empty && !i,
      downloaded: !empty && !i, fetchCommand: () => url, copyCommand: () => record.copied.push(url) }
  })
}

const readonly = () => { throw Error("Operation outside read-only Ollama visual capture") }
const state = reactive({
  async fetchInstalled() { record.catalogs.push("local") },
  installed, staticFetching: false, isService: true, installedFetched: true, static: onlineCatalog(),
  fetchStatic() { record.catalogs.push("static"); this.static = onlineCatalog() },
  brewFetching: false, brew: [{name: "ollama", version: versions[0], installed: false}],
  async fetchBrew() { record.catalogs.push("brew-refresh"); return true },
  fetchPort: readonly, fetchSdkman: readonly,
})
const app = baseStore()
app.envIndex = 1
app.config.setup.alias = {}
app.config.setup.proxy = { on: false, proxy: "" }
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
  currentPage: ref("/ollama"), showItem: ref(true), serviceFetching: ref(false),
  serviceRunning: computed(() => !!installed[0]?.run), serviceDisabled: ref(empty),
  serviceDisabledTooltip: ref(""), groupDo: readonly, switchChange: readonly, nav: readonly, stopNav: readonly,
})
const configPath = root + "/ollama.conf"
const files = new Map()
if (!empty) {
  files.set(root + "/ollama-" + installed[0].version + "-start-error.log",
    "Ollama visual fixture: address already in use\n")
  files.set(configPath, "OLLAMA_KEEP_ALIVE=10m\nOLLAMA_MAX_QUEUE=100\n")
  files.set(configPath + ".default", "")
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
const library = {
  qwen3: [{ name: "qwen3:0.6b", size: "523 MB" }, { name: "qwen3:4b", size: "2.5 GB" },
          { name: "qwen3:14b", size: "9.3 GB" }],
  llama3: [{ name: "llama3:8b", size: "4.7 GB" }],
  gemma3: [{ name: "gemma3:4b", size: "3.3 GB" }],
}
const local = [library.qwen3[0], library.llama3[0]]
let onData
export default {
  off(id) { record.closed.push(id) },
  on(channel) {
    if (channel !== "NodePty:data:mock") throw Error("Unexpected IPC subscription")
    return { then(handler) { onData = text => handler(channel, text) } }
  },
  send(channel, method, ...args) {
    const id = "fixture-" + (++sequence)
    record.requests.push({ id, channel, method, args })
    return { key: id, then(done) {
      const finish = data => queueMicrotask(() => done(id, { code: 0, data }))
      if (channel === "app-fork:ollama") {
        if (method === "allModel" && args[0]?.bin === installed[0]?.bin) finish(local.slice())
        else if (method === "fetchAllModels") finish(library)
        else if (method === "pcReport") finish({ memory: [{ Capacity: 16 * 1024 ** 3 }] })
        else if (method === "initConfig" && !files.has(configPath)) {
          files.set(configPath, "")
          files.set(configPath + ".default", "")
          finish(configPath)
        } else throw Error("Unexpected Ollama method " + method)
      } else if (channel === "NodePty:init") finish("mock")
      else if (method === "mock" && channel === "NodePty:exec") {
        const command = args[0][0]
        onData("$ " + command + "\r\n")
        if (command.endsWith("pull qwen3:4b")) {
          onData("pulling manifest\r\n")
          record.complete = () => {
            onData("success\r\n")
            local.push(library.qwen3[1])
            finish(true)
          }
        } else if (!command.endsWith("rm qwen3:0.6b")) throw Error("Unexpected command")
      } else if (method === "mock" && ["NodePty:stop", "NodePty:resize"].includes(channel)) finish(true)
      else throw Error("Unexpected IPC channel " + channel)
      return { catch() {} }
    } }
  },
  push: readonly, inspect: readonly, remove: readonly,
}
