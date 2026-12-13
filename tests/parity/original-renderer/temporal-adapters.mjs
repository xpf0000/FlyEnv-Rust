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
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { throw Error("Homebrew is outside Temporal visual capture") } }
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
const cli = flag === "temporal-cli"
if (!["temporal", "temporal-cli"].includes(flag)) throw Error("Unknown Temporal module")
const title = cli ? "Temporal-CLI" : "Temporal"
const upstream = cli ? "cli" : "temporal"
const versions = cli ? ["1.10.4", "1.9.1", "1.8.3", "1.7.3", "1.6.2"]
  : ["1.32.3", "1.31.6", "1.30.10", "1.29.7", "1.28.4"]
const record = window.temporalProbe = {
  flag, empty, requests: [], replies: [], closed: [], opens: [], failedOpens: [], copied: [],
  asyncErrors: [], fileReads: [], fileChecks: [], watchStarted: [], watchClosed: [], catalogs: [], serviceActions: [],
}
window.addEventListener("unhandledrejection", event => {
  record.asyncErrors.push(event.reason?.message ?? String(event.reason))
  if (event.reason?.message === "Temporal browser fixture failure") event.preventDefault()
})
const appPath = fixtureRoot + "/app/" + flag
const root = fixtureRoot + "/server/" + flag
const executable = cli ? "temporal" : "temporal-server"
const installed = reactive((empty ? [] : versions.slice(0, 2)).map((version, index) => {
  const path = (index ? fixtureRoot + "/existing/" + flag : appPath) + "/" + version
  return { path, version, bin: path + "/" + executable, enable: true, run: false, running: false, typeFlag: flag }
}))

function onlineCatalog() {
  const prefix = cli ? "temporal_cli" : "temporal"
  return versions.map((version, i) => {
    const asset = prefix + "_" + version + "_darwin_arm64.tar.gz"
    const url = "https://github.com/temporalio/" + upstream + "/releases/download/v" + version + "/" + asset
    return { version, url, name: title + "-" + version, installed: !empty && !i,
      downloaded: !empty && !i, fetchCommand: () => url, copyCommand: () => record.copied.push(url) }
  })
}

const readonly = () => { throw Error("Operation outside read-only Temporal visual capture") }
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
  currentVersion: ref(installed[0]), resetData: readonly, showCustomDir: readonly,
  serviceDo(name, row) {
    record.serviceActions.push([row.version, name])
    row.run = name !== "stop"
  },
})

const current = installed[0]
const confPath = root + (cli ? "/temporal-cli-v" + current?.version + ".conf" : "/config/temporal-v" + current?.version + ".yaml")
const uiPath = root + "/config/temporal-ui.yaml"
const fileEntries = empty ? {} : cli ? {
  [flag + "-" + current.version + "-start-out.log"]: "Temporal CLI visual fixture: dev service ready at 127.0.0.1:7233\n",
} : {
  [flag + "-" + current.version + "-start-out.log"]: "Temporal visual fixture: frontend bound to 127.0.0.1:7233\n",
  [flag + "-" + current.version + "-start-error.log"]: "",
  "temporal-ui-start-out.log": "Temporal UI visual fixture: serving http://127.0.0.1:8233/\n",
}
const files = new Map(Object.entries(fileEntries).map(([name, text]) => [root + "/" + name, text]))
function initialFile(path, text) {
  files.set(path, text)
  files.set(path + ".default", text)
}
let delayCheck = null
record.holdCliPortCheck = () => { delayCheck = {} }
record.releaseCliPortCheck = () => {
  const resolve = delayCheck?.resolve
  delayCheck = null
  if (!resolve) throw Error("No CLI read is delayed")
  resolve()
}
record.setUiPort = port => {
  if (cli) files.set(confPath, templates.cli.replace("ui-port=8233", "ui-port=" + port))
  else files.set(uiPath, templates.ui.replace("port: 8233", "port: " + port))
}
export const fs = {
  async existsSync(name) {
    record.fileChecks.push(name)
    if (cli && name === confPath && delayCheck)
      await new Promise(resolve => { delayCheck.resolve = resolve })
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
record.failNextOpen = false
export const shell = {
  async openExternal(url) {
    if (record.failNextOpen) {
      record.failNextOpen = false
      record.failedOpens.push(url)
      throw Error("Temporal browser fixture failure")
    }
    record.opens.push(url)
  },
  showItemInFolder(dir) { record.opens.push(dir) },
}

let sequence = 0
let uiInstalled = false
const pending = new Map()
const uiAsset = {
  version: "2.60.1",
  url: "https://github.com/temporalio/ui-server/releases/download/v2.60.1/ui-server_2.60.1_darwin_arm64.tar.gz",
}
record.reply = (method, code) => {
  const entry = [...pending].find(([_id, request]) => request.method === method)
  if (!entry) throw Error("No pending " + method + " request")
  const [id, request] = entry
  record.replies.push([method, code])
  const res = { code }
  if (code === 0) {
    if (method === "initConfig" || method === "initUiConfig") {
      const ui = method === "initUiConfig"
      initialFile(ui ? uiPath : confPath, ui ? templates.ui : cli ? templates.cli : templates.server)
      res.data = ui ? uiPath : confPath
    }
    if (method === "installUiLatest") uiInstalled = true
    if (method === "startUiServer") {
      if (!uiInstalled) throw Error("Temporal UI startup preceded installation")
      if (!files.has(uiPath)) initialFile(uiPath, templates.ui)
      res.data = { "APP-Service-Start-PID": "123", running: false }
    }
  }
  if (code === 1) res.msg = { error: "Temporal UI visual fixture failed" }
  request.done(id, res)
}
const methods = cli ? ["initConfig"] : [
  "initConfig", "initUiConfig", "uiServerInfo", "fetchUiLatest", "installUiLatest", "startUiServer",
]
export default {
  off(id) { pending.delete(id); record.closed.push(id) },
  send(channel, method, ...args) {
    if (channel !== "app-fork:" + flag || !methods.includes(method))
      throw Error("Unexpected IPC " + [channel, method].join(" "))
    if (["initConfig", "startUiServer"].includes(method) && args[0]?.bin !== current?.bin)
      throw Error("Unexpected version identity for " + method)
    if (method === "installUiLatest" && args[0]?.url !== uiAsset.url)
      throw Error("Unexpected UI release identity")
    const id = "fixture-" + (++sequence)
    record.requests.push({ id, channel, method, args })
    return { then(done) {
      pending.set(id, { method, done })
      if (method === "uiServerInfo")
        queueMicrotask(() => done(id, { code: 0, data: { installed: uiInstalled } }))
      if (method === "fetchUiLatest")
        queueMicrotask(() => done(id, { code: 0, data: uiAsset }))
      return { catch() {} }
    } }
  },
  push: readonly, inspect: readonly, remove: readonly,
}
