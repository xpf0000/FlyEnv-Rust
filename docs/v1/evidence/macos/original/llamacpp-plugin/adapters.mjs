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
const packs = import.meta.glob(
  "./src/lang/{en,zh}/{base,common,util,service,versionmanager}.json",
  {
    eager: true,
    import: "default",
  },
)
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}

import { settingFields } from "./plugins/llamacpp/shared/launchOptions"
export const flag = "llama-cpp"
export const AppI18n = () => ({ global: { locale: document.documentElement.lang } })
export class ModuleStaticItem {}
export const base = "/private/tmp/flyenv-llama/server"
const prefix = base + "/llama-cpp/runtimes/b10545-macos-arm64-metal"
const folder = base + "/llama-cpp/models"
const repoId = "Example/Vision-GGUF"
const file = (path, size, standalone = false) => ({
  repoId,
  revision: "main",
  path,
  size,
  standalone,
})
const models = [
  file("Vision-Q4_K_M.gguf", 2800000000, true),
  file("mmproj-Vision-f16.gguf", 640000000),
  file("Vision-Q8_0.gguf", 5300000000, true),
  file("Vision-00001-of-00002.gguf", 3000000000),
].map((f) => ({ ...f, mtimeMs: 1, localPath: folder + "/" + f.path, managedRoot: folder }))
const installed = reactive([
  {
    path: prefix,
    bin: prefix + "/bin/llama-server",
    pid: 0,
    version: "b10545",
    typeFlag: flag,
    enable: true,
    run: false,
    running: false,
    flag: "metal",
    note: JSON.stringify({ platform: "macos", arch: "arm64", backend: "metal" }),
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
  persisted: [],
  installed,
  status(run, running = false) {
    Object.assign(installed[0], { run, running, pid: run ? 4123 : 0 })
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
  isService: true,
  installedFetched: true,
  brewFetching: false,
  static: [],
  staticFetching: false,
  async fetchInstalled() {
    return installed
  },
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
export const shell = { openExternal: reject, openPath: reject, showItemInFolder: reject }
export const dialog = { showOpenDialog: reject }
const storage = new Map([["flyenv-llama-cpp-models", initial ? [] : models]])
export const StorageGetAsync = async (key) => {
  if (!key.startsWith("flyenv-llama-cpp-")) reject()
  return structuredClone(storage.get(key))
}
export const StorageSetAsync = async (key, data) => {
  if (!key.startsWith("flyenv-llama-cpp-")) reject()
  probe.persisted.push(key)
  storage.set(key, structuredClone(data))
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
const logs = ["out", "error"].map((name) => ({
  name: name === "out" ? "stdout" : "stderr",
  path: base + "/llama-cpp/logs/llama-cpp-b10545-start-" + name + ".log",
  exists: true,
}))
export function initialize() {
  files.set(logs[0].path, "server listening at http://127.0.0.1:8080\n")
  files.set(
    logs[1].path,
    "llama_model_loader: loaded metadata\nggml_metal_init: using device Metal0\n",
  )
}
function prepared(port = 8080) {
  const args = [
    "--model",
    models[0].localPath,
    "--host",
    "127.0.0.1",
    "--port",
    String(port),
    "--ctx-size",
    "8192",
    "--threads",
    "4",
  ]
  return {
    runtimeKey: '{"platform":"macos"}',
    cwd: prefix,
    display: [installed[0].bin, ...args].join(" "),
    args,
    dependencies: [],
    resolvedInput: { service: { host: "127.0.0.1", port } },
  }
}
function reply(method, args) {
  switch (method) {
    case "getLaunchState":
      if (!installed[0]?.run) return { kind: "stopped" }
      return {
        kind: "running-known",
        active: { launch: prepared(8090), observation: { modalities: ["text"] } },
      }
    case "scanModelsDirectory":
      return {
        models: probe.replaced ? [{ ...models[0], mtimeMs: 2 }] : [],
        skipped: probe.warning ? ["Skipped unreadable directory"] : [],
      }
    case "inspectLocalModelFiles":
      return args[0].map((path) => ({ path, status: "available" }))
    case "listLogFiles":
      return logs
    case "fetchRuntimeVariants":
      return (args[0] === "stable" ? ["b10546", "b10545"] : ["b10547"]).map((release) => ({
        release,
        platform: "macos",
        arch: "arm64",
        backend: "metal",
        size: 45000000,
        assetName: "llama-" + release + "-bin-macos-arm64.tar.gz",
        assetUrl:
          "https://github.com/ggml-org/llama.cpp/releases/download/" +
          release +
          "/llama-" +
          release +
          "-bin-macos-arm64.tar.gz",
      }))
    case "cancelModelDownload":
      if (args[0] !== probe.pendingId) reject()
      queueMicrotask(() => probe.complete())
      return true
    case "pcReport":
      return { memory: { Capacity: 16 * 1024 ** 3 } }
    case "searchHubModels":
      return args[0] === "absent" ? [] : [{ id: repoId }, { id: "Example/Small-GGUF" }]
    case "getHubModelFiles":
      return [models[0], file("Vision-Q5_K_M.gguf", 3600000000, true), models[1]]
    case "getRuntimeCapabilities": {
      const byAlias = {}
      for (const flag of ["--list-devices", ...settingFields.map((f) => f.flag)])
        byAlias[flag] = {
          canonicalName: flag,
          aliases: [flag],
          arity: 1,
          helpLine: flag + " auto all",
        }
      return { status: "known", byAlias, help: "" }
    }
    case "getRuntimeDevices":
      return [{ name: "Metal0", description: "Apple Silicon" }]
    case "prepareModelLaunch":
      return { issues: [], prepared: prepared() }
    default:
      reject()
  }
}

export default {
  beforeEach() {
    return () => {}
  },
  send(channel, method, ...args) {
    if (channel !== "app-fork:" + flag && !(channel === "app-fork:ollama" && method === "pcReport"))
      reject()
    const key = method + "-" + probe.requests.length
    probe.requests.push({
      channel,
      method,
      param:
        method === "cancelModelDownload" || method === "downloadHubModelFile"
          ? "sample-download"
          : typeof args[0] === "string"
            ? args[0]
            : undefined,
    })
    return {
      key,
      then(fn) {
        const finish = () => fn(key, { code: 0, data: reply(method, args) })
        if (method === "downloadHubModelFile") {
          probe.pendingId = args[0]
          probe.complete = () => {
            delete probe.pendingId
            delete probe.complete
            fn(key, { code: 1, msg: "Cancelled" })
          }
          fn(key, {
            code: 200,
            msg: { "APP-On-Progress": { downloaded: 1440000000, total: 3600000000 } },
          })
        } else if (method === probe.defer) {
          probe.release = () => {
            delete probe.defer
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
