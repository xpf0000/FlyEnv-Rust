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
export const homebrewUpgrade = {
  busy: false,
  catalogs: {},
  async loadCatalog() {
    reject()
  },
}
export function VueExtend(component, data) {
  return createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
}
const packs = import.meta.glob("./src/lang/{en,zh}/{util,service,versionmanager}.json", {
  eager: true,
  import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}

import { defaultConfig, normalizeProxy, proxyToToml } from "./plugins/frpc/config"
import { t } from "./plugins/frp-shared/lang/render"
export const flag = new URLSearchParams(location.search).get("module") ?? "frpc"
export const AppI18n = () => ({ global: { locale: document.documentElement.lang } })
export function reactiveBind(instance) {
  const obj = reactive(instance)
  for (const name of Object.getOwnPropertyNames(Object.getPrototypeOf(obj))) {
    if (name !== "constructor" && typeof obj[name] === "function") obj[name] = obj[name].bind(obj)
  }
  return obj
}

export const base = "/private/tmp/flyenv-frp/server"
const folder = base + "/" + flag + "/"
const prefix = "/private/tmp/flyenv-frp/app/" + flag + "/0.65.0"
const installed = reactive([
  {
    path: prefix,
    bin: prefix + "/" + flag,
    version: "0.65.0",
    typeFlag: flag,
    enable: true,
    run: false,
    running: false,
    async restart() {
      probe.restarts++
      return false
    },
  },
])
const current = ref(installed[0])
const probe = (window.probe = {
  errors: [],
  requests: [],
  detached: [],
  reads: [],
  checks: [],
  watchers: [],
  closed: [],
  catalogs: 0,
  restarts: 0,
  dashboard: "http://127.0.0.1:7500",
  status(run, running = false) {
    Object.assign(installed[0], { run, running })
  },
  dropLog() {
    if (!files.delete(folder + flag + ".log")) reject()
  },
})
window.addEventListener("error", (e) => probe.errors.push(e.message))
window.addEventListener("unhandledrejection", (e) => probe.errors.push(String(e.reason)))
function reject() {
  probe.errors.push("Unexpected external operation")
  throw Error("No external operations permitted")
}
export const AppServiceModule = {}
export const AsideSetup = () => ({
  showItem: true,
  currentPage: "/" + flag,
  serviceRunning: computed(() => installed.some((x) => x.run)),
  serviceDisabled: computed(() => installed.some((x) => x.running)),
  serviceFetching: ref(false),
  groupDo: reject,
  switchChange: reject,
  nav: reject,
  stopNav: reject,
})
const state = reactive({
  installed,
  staticFetching: false,
  isService: true,
  installedFetched: true,
  static: ["0.65.0", "0.64.0"].map((version, i) => ({
    version,
    url: "https://example.invalid/" + version,
    name: flag + "-" + version,
    installed: !i,
    downloaded: !i,
    fetchCommand: reject,
    copyCommand: reject,
  })),
  fetchStatic() {
    probe.catalogs++
  },
  fetchBrew: reject,
  fetchPort: reject,
  fetchSdkman: reject,
})
const store = {
  LibUse: reactive({}),
  module(id) {
    if (id !== flag) reject()
    return state
  },
  currentVersion: () => current.value,
}
const app = baseStore()
app.envIndex = 1
app.config.setup.alias = {}
app.config.server[flag] = { current: installed[0] }
export const AppStore = () => app
export const BrewStore = () => store
export const ServiceActionStore = {
  pathSeting: {},
  allPath: [],
  isInEnv: () => false,
  isInAppEnv: () => false,
}
export const installedVersionNote = () => ""
export const installedVersionNoteKey = (row) => row.bin
export const setInstalledVersionNote = reject
export const homebrewDelete = reject
export const versionDelete = reject
export const staticVersionDel = reject
export const AsyncComponentShow = reject
export const shell = { openExternal: reject, showItemInFolder: reject }
export const clipboard = { writeText: reject }
export const Setup = () => ({
  fetching: ref(false),
  appStore: app,
  versions: computed(() => installed),
  versionRunning: computed(() => installed.some((row) => row.running)),
  editingNoteKey: ref(undefined),
  editingNoteValue: ref(""),
  noteKey: installedVersionNoteKey,
  getNote: installedVersionNote,
  isInEnv: ServiceActionStore.isInEnv,
  isInAppEnv: ServiceActionStore.isInAppEnv,
  currentVersion: ref(installed[0]),
  resetData: reject,
  showCustomDir: reject,
  serviceDo: reject,
})

export const fs = {
  async existsSync(name) {
    probe.checks.push(name)
    return files.has(name)
  },
  async readFile(name) {
    probe.reads.push(name)
    if (!files.has(name)) reject()
    return files.get(name)
  },
  writeFile: reject,
  stat: reject,
}
export class FileWatcher {
  constructor(name) {
    this.name = name
    probe.watchers.push(name)
  }
  close() {
    probe.closed.push(this.name)
  }
}

const files = new Map()
const profile = (name) => ({ name, path: folder + name, active: name === "frpc.toml", note: "" })
const profiles = [profile("frpc.toml"), { ...profile("office.toml"), note: "Office" }]
const proxies = [
  { name: "ssh", type: "tcp", localPort: 22, remotePort: 6022 },
  {
    name: "docs",
    type: "https",
    localPort: 8080,
    customDomains: ["docs.example.test", "api.example.test"],
    crtPath: "/fixture/docs.crt",
    keyPath: "/fixture/docs.key",
  },
].map((row) => ({ ...normalizeProxy(row), editable: true }))
proxies.push({ name: "legacy", type: "stcp", localIP: "127.0.0.1", localPort: 8899, editable: false })
export function initialize() {
  files.set(folder + flag + ".log", "[2026-12-16 09:00:00] [I] " + flag + " started\n")
  files.set(
    folder + "frps.toml",
    [
      'bindAddr = "127.0.0.1"',
      "bindPort = 7000",
      "",
      'webServer.addr = "127.0.0.1"',
      "webServer.port = 7500",
      "",
      'log.to = "console"',
      "log.disablePrintColor = true",
      "",
    ].join("\n"),
  )
  files.set(folder + "office.toml", "# Office\n" + defaultConfig(t))
  files.set(folder + "frpc.toml", defaultConfig(t) + proxies.map(proxyToToml).join("\n") + "\n")
}

// All responses stay in memory. Only the renderer and shared pure validation
// functions execute. The adapter deliberately has no Node or host bridge.
function reply(method, args) {
  const [a, b] = args
  switch (method) {
    case "initConfig":
      return folder + "frps.toml"
    case "getDashboard":
      return probe.dashboard
    case "getProxies":
      return { profile: "frpc.toml", rows: probe.empty ? [] : proxies }
    case "listConfigs":
      return profiles
    case "createConfig":
      if (!a) throw Error(t("invalidFileName"))
      profiles.push({ ...profile(a + ".toml"), note: b })
      files.set(folder + a + ".toml", defaultConfig(t))
      return true
    case "setConfigNote":
      profiles.find((row) => row.name === a).note = b.trim()
      return true
    case "deleteConfig":
      profiles.splice(
        profiles.findIndex((row) => row.name === a),
        1,
      )
      files.delete(folder + a)
      return false
    case "addProxy":
      proxies.push({ ...normalizeProxy(b, t), editable: true })
      return true
    case "removeProxy":
      proxies.splice(
        proxies.findIndex((row) => row.name === b),
        1,
      )
      return true
    default:
      reject()
  }
}
function dispatch(channel, method, ...args) {
  const key = method + "-" + probe.requests.length
  probe.requests.push({ channel, method, args })
  const respond = (fn) => {
    if (channel === "App-Node-FN") {
      if (method === "shell" && args[0] === "openExternal" && args[1] === "http://127.0.0.1:7500")
        return fn(key, true)
      if (method === "dialog" && args[0] === "showOpenDialog")
        return fn(key, { canceled: true, filePaths: [] })
      reject()
    }
    if (channel !== "app-fork:" + flag) reject()
    if (probe.fail) return fn(key, { code: 1, msg: t("fileMissing") })
    try {
      fn(key, { code: 0, data: structuredClone(reply(method, args)) })
    } catch (error) {
      fn(key, { code: 1, msg: error.message })
    }
  }
  return {
    key,
    then(fn) {
      if (probe.defer)
        probe.release = () => {
          probe.defer = false
          respond(fn)
        }
      else queueMicrotask(() => respond(fn))
    },
  }
}
export default {
  send: dispatch,
  sendSensitive: dispatch,
  off(key) {
    probe.detached.push(key)
  },
  push: reject,
  inspect: reject,
  remove: reject,
}
