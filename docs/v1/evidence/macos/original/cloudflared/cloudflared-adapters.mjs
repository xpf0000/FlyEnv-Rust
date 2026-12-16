import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { AppModuleSetup } from "./src/render/core/Module"
export { dialog, nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
const license = reactive({ isActive: false })
export const SetupStore = () => license
export const SdkmanSetup = {}
export const BrewSetup = {}
export const MacPortsSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { record.catalogs.push("brew") } }
export function VueExtend(component, data) {
  return createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
}
const packs = import.meta.glob("./src/lang/{en,zh}/{util,service,versionmanager,host,setup,menu}.json", {
  eager: true, import: "default",
})
export function I18nT(key, params = {}) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  const text = parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
  return text.replace(/\{(\w+)\}/g, (whole, name) => params[name] ?? whole)
}

const query = new URLSearchParams(location.search)
const flag = query.get("module")
const empty = query.get("empty") === "1"
if (flag !== "cloudflared") throw Error("Unknown Cloudflared visual module")
const versions = ["2026.1.1", "2025.12.1", "2025.11.1", "2025.10.1", "2025.9.0"]
const record = window.cloudflaredProbe = {
  empty, requests: [], closed: [], opens: [], copied: [], fileReads: [], fileChecks: [],
  license, saved: [], watchStarted: [], watchClosed: [], catalogs: [], serviceActions: [],
}
const appPath = fixtureRoot + "/app/" + flag
const executable = "cloudflared"
const installed = reactive((empty ? [] : [versions[0], versions[1]]).map((version, index) => {
  const path = (index ? fixtureRoot + "/existing/" + flag : appPath) + "/" + version
  return { path, version, bin: path + "/" + executable, enable: true, run: false, running: false, typeFlag: flag }
}))

function onlineCatalog() {
  return versions.map((version, i) => {
    const asset = "cloudflared-darwin-arm64.tgz"
    const url = "https://github.com/cloudflare/cloudflared/releases/download/" + version + "/" + asset
    return { version, url, name: "Cloudflared-" + version, installed: !empty && !i,
      downloaded: !empty && !i, fetchCommand: () => url, copyCommand: () => record.copied.push(url) }
  })
}

const readonly = () => { throw Error("Operation outside read-only Cloudflared visual capture") }
const state = reactive({
  installed, staticFetching: false, isService: false, installedFetched: true, static: onlineCatalog(),
  fetchStatic() { record.catalogs.push("static"); this.static = onlineCatalog() },
  brewFetching: false, brew: [{name: "cloudflared", version: versions[0], installed: false}],
  async fetchBrew() { record.catalogs.push("brew-refresh"); return true },
  fetchPort: readonly, fetchSdkman: readonly,
})
const app = baseStore()
app.envIndex = 1
app.hosts = [{name: "dashboard.test", alias: "api.test\ndashboard.test"}]
app.currentPage = query.get("tunnel") === "1" ? "/cloudflare-tunnel" : "/cloudflared"
app.versionInitiated = true
app.config.setup.common = { showItem: {} }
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
export const clipboard = { async writeText(text) { record.copied.push(text) } }
export const Setup = () => ({
  fetching: ref(false), appStore: app, versions: computed(() => installed),
  versionRunning: computed(() => installed.some(row => row.running)),
  editingNoteKey: ref(undefined), editingNoteValue: ref(""),
  noteKey: installedVersionNoteKey, getNote: installedVersionNote,
  isInEnv: ServiceActionStore.isInEnv, isInAppEnv: ServiceActionStore.isInAppEnv,
  currentVersion: ref(installed[0]), resetData() { record.catalogs.push("refresh") }, fetchData() { record.catalogs.push("installed") }, showCustomDir: readonly,
})

export const AppServiceModule = {}
export const AsideSetup = () => ({
  currentPage: ref(app.currentPage), showItem: ref(true), serviceFetching: ref(false),
  serviceRunning: computed(() => !!installed[0]?.run), serviceDisabled: ref(empty),
  serviceDisabledTooltip: ref(""), groupDo: readonly, switchChange: readonly, nav: readonly, stopNav: readonly,
})
const files = new Map()
export const fs = {
  async existsSync(name) {
    record.fileChecks.push(name)
    return files.has(name)
  },
  async readFile(name) {
    if (!name.startsWith(fixtureRoot + "/server/cloudflare-tunnel/")) throw Error("Outside fixture file scope")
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
const storeKey = "flyenv-cloudflare-tunnel-store"
export const StorageGetAsync = async key => {
  if (key !== storeKey) throw Error("Unexpected storage read")
  return []
}
export const StorageSetAsync = async (key, items) => {
  if (key !== storeKey) throw Error("Unexpected storage write")
  record.saved.push(items)
}
const zone = { id: "zone-fixture", name: "example.test", account: { id: "account-fixture", name: "Fixture" } }
export default {
  off(id) { record.closed.push(id) },
  send(channel, method, input) {
    if (channel !== "app-fork:cloudflare-tunnel") throw Error("Unexpected channel " + channel)
    const key = "fixture-" + (++sequence)
    record.requests.push({ key, method })
    return { key, then(done) {
      const finish = data => queueMicrotask(() => done(key, { code: 0, data }))
      if (method === "fetchAllZone") finish([zone])
      else if (method === "fetchTunnel") {
        files.set(fixtureRoot + "/server/cloudflare-tunnel/" + input.id + "-error.log",
          "Cloudflare Tunnel visual fixture: connection closed\n")
        if (record.failCreation) done(key, {code: 1, msg: "Fixture error"})
        else finish({ tunnelId: "mock-id", tunnelToken: "mock-value", tunnelName: input.tunnelName })
      } else if (method === "start") {
        done(key, { code: 200 })
        const started = () => finish({ "APP-Service-Start-PID": 7777 })
        if (record.hold) record.finish = started
        else started()
      } else if (method === "stopService") finish(true)
      else throw Error("Unexpected method " + method)
      return { catch() {} }
    } }
  },
  push: readonly, inspect: readonly, remove: readonly,
}
