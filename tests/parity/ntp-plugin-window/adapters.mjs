import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { dialog, nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
export const SetupStore = () => ({ isActive: false })
export const SdkmanSetup = {}
export const BrewSetup = {}
export const MacPortsSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { reject() } }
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

import {
  configName, defaultSettings, errorLogName, ntpModuleId as flag, serviceLogName, updateConfig,
} from "./plugins/ntp-server/config"
export const AppI18n = () => ({ global: { locale: document.documentElement.lang } })
export function reactiveBind(instance) {
  const obj = reactive(instance)
  for (const name of Object.getOwnPropertyNames(Object.getPrototypeOf(obj))) {
    if (name !== "constructor" && typeof obj[name] === "function") obj[name] = obj[name].bind(obj)
  }
  return obj
}

export const base = "/private/tmp/flyenv-ntp/server"
const folder = base + "/" + flag + "/"
const path = folder + configName
const prefix = "/private/tmp/flyenv-ntp/app/ntp-server-0.0.3"
const installed = reactive([{
  path: prefix, bin: prefix + "/ntp-server", version: "0.0.3", typeFlag: flag,
  enable: true, run: false, running: false,
}])
const probe = window.probe = {
  errors: [], requests: [], reads: [], checks: [], watchers: [], closed: [], catalogs: 0,
  status(run, running = false) { Object.assign(installed[0], { run, running }) },
}
window.addEventListener("error", e => probe.errors.push(e.message))
window.addEventListener("unhandledrejection", e => probe.errors.push(String(e.reason)))
function reject() {
  probe.errors.push("Unexpected external operation")
  throw Error("No external operations permitted")
}
export const AppServiceModule = {}
export const AsideSetup = () => ({
  showItem: true, currentPage: "/" + flag, serviceRunning: computed(() => installed.some(x => x.run)),
  serviceDisabled: computed(() => installed.some(x => x.running)), serviceFetching: ref(false),
  groupDo: reject, switchChange: reject, nav: reject, stopNav: reject,
})
const state = reactive({
  installed, staticFetching: false, isService: true, installedFetched: true,
  static: ["0.0.3", "0.0.2"].map((version, i) => ({
    version, url: "https://example.invalid/" + version, name: "ntp-server-" + version,
    installed: !i, downloaded: !i, fetchCommand: reject, copyCommand: reject,
  })),
  fetchStatic() { probe.catalogs++ },
  fetchBrew: reject, fetchPort: reject, fetchSdkman: reject,
})
const store = { LibUse: reactive({}), module(id) {
  if (id !== flag) reject()
  return state
}, currentVersion: () => installed[0] }
const app = baseStore()
app.envIndex = 1
app.config.setup.alias = {}
app.config.server[flag] = { current: installed[0] }
export const AppStore = () => app
export const BrewStore = () => store
export const ServiceActionStore = { pathSeting: {}, allPath: [], isInEnv: () => false, isInAppEnv: () => false }
export const installedVersionNote = () => ""
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = reject
export const homebrewDelete = reject
export const versionDelete = reject
export const staticVersionDel = reject
export const AsyncComponentShow = reject
export const shell = { openExternal: reject, showItemInFolder: reject }
export const clipboard = { writeText: reject }
export const Setup = () => ({
  fetching: ref(false), appStore: app, versions: computed(() => installed),
  versionRunning: computed(() => installed.some(row => row.running)),
  editingNoteKey: ref(undefined), editingNoteValue: ref(""),
  noteKey: installedVersionNoteKey, getNote: installedVersionNote,
  isInEnv: ServiceActionStore.isInEnv, isInAppEnv: ServiceActionStore.isInAppEnv,
  currentVersion: ref(installed[0]), resetData: reject, showCustomDir: reject, serviceDo: reject,
})

const files = new Map([
  [path, JSON.stringify(updateConfig({}, defaultSettings()), null, 2) + "\n"],
  [folder + serviceLogName, "2026-12-16 09:00:00 Listening on 0.0.0.0:12300\n2026-12-16 09:00:12 Client 127.0.0.1\n"],
  [folder + errorLogName, "2026-12-16 08:55:31 listen udp :12300: bind: address already in use\n"],
])
export const fs = {
  async existsSync(name) { probe.checks.push(name); return files.has(name) },
  async readFile(name) {
    probe.reads.push(name)
    if (!files.has(name)) reject()
    return files.get(name)
  },
  writeFile: reject, stat: reject,
}
export class FileWatcher {
  constructor(name) { this.name = name; probe.watchers.push(name) }
  close() { probe.closed.push(this.name) }
}
export async function forkTerminalRequest(channel, args, _message, timeout) {
  if (channel !== "app-fork:" + flag || args.length !== 1 || timeout !== 30000) reject()
  const method = args[0]
  probe.requests.push(method)
  if (method === "initConfig") return probe.failInit ? { code: 1, msg: "Fixture unavailable" } : { code: 0, data: path }
  if (method === "getSettings") return probe.failUsage ? { code: 1 } : {
    code: 0, data: { path, exists: true, settings: { ...defaultSettings(), host: probe.host || "0.0.0.0" } },
  }
  reject()
}
export default { send: reject, push: reject, inspect: reject, off: reject, remove: reject }
