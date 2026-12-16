import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { nativeTheme } from "./fixture-adapters.mjs"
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

import { OpenSearchT } from "./plugins/opensearch/render/lang"
export const flag = "opensearch"
export const AppI18n = () => ({ global: { locale: document.documentElement.lang } })
export function reactiveBind(instance) {
  const obj = reactive(instance)
  for (const name of Object.getOwnPropertyNames(Object.getPrototypeOf(obj))) {
    if (name !== "constructor" && typeof obj[name] === "function") obj[name] = obj[name].bind(obj)
  }
  return obj
}

export const base = "/private/tmp/flyenv-opensearch/server"
const prefix = "/opt/homebrew/Cellar/opensearch/2.19.0"
const folder = prefix + "/libexec/config/"
const log = "/opt/homebrew/var/log/opensearch/local-search.log"
const installed = reactive([
  {
    path: prefix,
    bin: prefix + "/bin/" + flag,
    pid: 0,
    version: "2.19.0",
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
const initial = new URLSearchParams(location.search).get("initial")
if (initial) installed.splice(0)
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
  external: [],
  dialogs: [],
  persisted: [],
  devMode: false,
  dashboard: "http://127.0.0.1:5601",
  status(run, running = false) {
    Object.assign(installed[0], { run, running, pid: run ? 4123 : 0 })
  },
  dropLog() {
    if (!files.delete(log)) reject()
  },
})
window.addEventListener("error", (e) => probe.errors.push(e.message))
window.addEventListener("unhandledrejection", (e) => {
  probe.errors.push(String(e.reason))
  // The capture checks the literal "cancel" once, immediately after cancel.
  if (e.reason === "cancel") e.preventDefault()
})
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
  isService: true,
  installedFetched: true,
  brewFetching: false,
  brew: [{ name: flag, version: "2.19.0", installed: !initial }],
  fetchStatic: reject,
  fetchBrew: reject,
  fetchPort: reject,
  fetchSdkman: reject,
})
const store = {
  LibUse: reactive({ [flag]: "static" }),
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
export const shell = {
  async openExternal(url) {
    if (url !== "http://127.0.0.1:5601" && url !== "https://opensearch.org/downloads/") reject()
    probe.external.push(url)
    if (probe.failBrowser) throw Error("Simulated browser failure")
  },
  async openPath(dir) {
    if (!dir.startsWith(folder + "flyenv-tls/")) reject()
    probe.external.push(dir)
  },
  showItemInFolder: reject,
}
export const dialog = {
  async showOpenDialog(options) {
    probe.dialogs.push(options)
    return { canceled: !probe.selected, filePaths: probe.selected ? [probe.selected] : [] }
  },
}
export const StorageGetAsync = async (key) => {
  if (key !== "flyenv-opensearch-dev-mode") reject()
  return {}
}
export const StorageSetAsync = async (key, data) => {
  if (key !== "flyenv-opensearch-dev-mode") reject()
  probe.persisted.push(data)
}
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
const source =
  "cluster.name: local-search\nnode.name: localhost\npath.logs: /opt/homebrew/var/log/opensearch\n"
const yml = folder + "opensearch.yml"
export function initialize() {
  files.set(yml, source)
  files.set(folder + "jvm.options", "-Xms512m\n-Xmx512m\n")
  files.set(folder + "log4j2.properties", "status = error\nrootLogger.level = info\n")
  files.set(log, "[2026-12-16T09:00:00,000][INFO ][o.o.n.Node] [localhost] started\n")
}

function reply(method, args) {
  const [version, input] = args
  if (version.path !== prefix || version.bin !== prefix + "/bin/opensearch") reject()
  switch (method) {
    case "applyDevMode":
      probe.devMode = input
      files.set(yml, source + (input ? "plugins.security.disabled: true\n" : ""))
      return true
    case "fetchDevModeState":
      return probe.devMode
    case "prepareDashboards":
      return { prepared: true, generation: "demo-generation" }
    case "openDashboards":
      if (input !== "demo-generation") reject()
      return { url: probe.dashboard }
    case "configureLocalTLS":
      if (version.run || version.running) reject()
      probe.devMode = false
      files.set(yml, source + "plugins.security.ssl.http.enabled: true\n")
      return {
        directory: folder + "flyenv-tls/6bfa7be9-1cb2-4377-90ab-b92e606095b3",
        backup: yml + ".flyenv-07134965-d069-4042-8409-bdd340b4a688.bak",
        caCert: input.caCert,
      }
    default:
      reject()
  }
}

// No host bridge. Keep progress notifications and the terminal response separate.
export default {
  send(channel, method, ...args) {
    if (channel !== "app-fork:" + flag) reject()
    const key = method + "-" + probe.requests.length
    probe.requests.push({ channel, method, args })
    return {
      key,
      then(fn) {
        const finish = () => {
          if (probe.fail) return fn(key, { code: 1, msg: OpenSearchT(probe.fail) })
          fn(key, { code: 0, data: reply(method, args) })
        }
        if (probe.defer === method) {
          probe.progress = (stage) => fn(key, { code: 200, msg: { "APP-On-Progress": { stage } } })
          probe.release = (next = "") => {
            probe.defer = next
            delete probe.progress
            delete probe.release
            finish()
          }
        } else queueMicrotask(finish)
      },
    }
  },
  off(key) {
    probe.detached.push(key)
  },
  push: reject,
  inspect: reject,
  remove: reject,
}
