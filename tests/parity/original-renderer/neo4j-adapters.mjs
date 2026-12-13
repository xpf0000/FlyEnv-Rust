import { computed, createApp, reactive, ref } from "vue"
import { SHA256 } from "crypto-js"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { AppModuleSetup } from "./src/render/core/Module"
export { dialog, nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
export const SetupStore = () => ({ isActive: false })
export const SdkmanSetup = {}
export const BrewSetup = {}
export const MacPortsSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { throw Error("Unexpected package manager request") } }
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
const empty = query.get("empty") === "1"
const java25Only = query.get("java") === "25"
const base = "/private/tmp/flyenv-neo4j-preview"
export const serviceDirectory = base + "/server/neo4j"
const record = window.neo4jProbe = {
  requests: [], closed: [], opens: [], copied: [], routes: [], storageReads: [], storageWrites: [],
  fileReads: [], fileChecks: [], watchStarted: [], watchClosed: [], catalogs: [], actions: [],
}

const versions = ["2026.11.0", "2025.09.0", "5.26.35", "5.23.0"]
const installed = reactive((empty ? [] : [versions[0], versions[2], "5.22.0"]).map((version, i) => {
  const path = i === 0 ? base + "/app/neo4j/" + version :
    i === 1 ? "/opt/homebrew/Cellar/neo4j/" + version + "/libexec" : "/visual/custom/neo4j-" + version
  return { path, version, bin: path + "/bin/neo4j", enable: i !== 2, run: false, running: false,
    typeFlag: "neo4j", ...(i === 2 ? { error: "Neo4j 5.22.0 is not supported; minimum version is 5.23.0" } : {}) }
}))
const javaHome = version => "/visual/java/" + version + ".jdk/Contents/Home"
const jdk = (version, num) => ({ version, num, path: javaHome(version), bin: javaHome(version) + "/bin/java" })
const java = reactive({ installed: java25Only ? [jdk("25.0.1", 250)] :
  [jdk("21.0.6", 210), jdk("25.0.1", 250), jdk("21.0.8", 210)] })
const chosen = ref(installed[0])
function onlineCatalog() {
  return versions.map((version, index) => {
    const url = "https://dist.neo4j.org/neo4j-community-" + version + "-unix.tar.gz"
    return { version, url, name: "Neo4j-" + version, installed: !empty && (index === 0 || index === 2),
      fetchCommand: () => url, copyCommand: () => record.copied.push(url) }
  })
}
const state = reactive({
  installed, installedFetched: true, isService: true, staticFetching: false,
  static: onlineCatalog(),
  fetchStatic() { record.catalogs.push("static"); this.static = onlineCatalog() },
  fetchBrew() { throw Error("Unexpected Homebrew catalog") },
  fetchPort() { throw Error("Unexpected MacPorts catalog") },
  fetchSdkman() { throw Error("Unexpected SDKMAN catalog") },
})
const context = {
  LibUse: reactive({}),
  module(flag) {
    if (flag === "neo4j") return state
    if (flag === "java") return java
    throw Error("Unexpected module request: " + flag)
  },
  currentVersion(flag) {
    if (flag !== "neo4j") throw Error("Unexpected current version request: " + flag)
    return chosen.value
  },
}
const app = baseStore()
app.envIndex = 1
app.config.setup.alias = {}
app.config.server.neo4j = { current: installed[0] }
export const AppStore = () => app
export const BrewStore = () => context
record.select = index => {
  chosen.value = installed[index]
  app.config.server.neo4j.current = chosen.value
}
record.begin = () => { installed[0].running = true }
record.ready = () => { installed[0].running = false; installed[0].run = true }

const storage = new Map()
export async function StorageGetAsync(key) {
  record.storageReads.push(key)
  return storage.get(key)
}
export async function StorageSetAsync(key, bindings) {
  storage.set(key, structuredClone(bindings))
  record.storageWrites.push({ key, bindings })
}
export const AppServiceModule = {}
export function AsideSetup(flag) {
  if (flag !== "neo4j") throw Error("Unexpected aside module: " + flag)
  return {
    showItem: ref(false), serviceDisabled: ref(false), serviceDisabledTooltip: ref(""),
    serviceFetching: ref(false), serviceRunning: computed(() => installed.some(row => row.run)),
    currentPage: ref("/neo4j"), groupDo() {}, switchChange() {}, nav() {}, stopNav() {},
  }
}
export const ServiceActionStore = { pathSeting: {}, allPath: [],
  isInEnv: row => row.bin === installed[1]?.bin, isInAppEnv: row => row.bin === installed[0]?.bin }
export const installedVersionNote = row => row.bin === installed[0]?.bin ? "Local" : ""
const readonly = () => { throw Error("Operation outside isolated Neo4j visual capture") }
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = readonly
export const homebrewDelete = readonly
export const versionDelete = readonly
export const staticVersionDel = readonly
export const AsyncComponentShow = readonly
export const shell = {
  async openExternal(url) { record.opens.push(url) },
  showItemInFolder(dir) { record.opens.push(dir) },
}
export const clipboard = { writeText(text) { record.copied.push(text) } }
export const Setup = () => ({
  fetching: ref(false), appStore: app, versions: computed(() => installed),
  versionRunning: computed(() => installed.some(row => row.running)),
  editingNoteKey: ref(undefined), editingNoteValue: ref(""),
  noteKey: installedVersionNoteKey, getNote: installedVersionNote,
  isInEnv: ServiceActionStore.isInEnv, isInAppEnv: ServiceActionStore.isInAppEnv,
  currentVersion: chosen, resetData: readonly, showCustomDir: readonly,
  async serviceDo(name, row) {
    record.actions.push({ name, version: row.version })
    if (name === "start") {
      row.running = true
      const parameters = await state.startExtParam(row)
      record.actions.at(-1).parameters = parameters
      return
    }
    if (name === "stop") {
      record.actions.at(-1).parameters = await state.stopExtParam(row)
      row.run = false
      return
    }
    readonly()
  },
})

const files = new Map()
const instance = row => serviceDirectory + "/instances/" + SHA256(row.path).toString().slice(0, 16)
const logPaths = row => [
  { name: "start-out", path: instance(row) + "/logs/start-out.log" },
  { name: "start-error", path: instance(row) + "/logs/start-error.log" },
  { name: "neo4j.log", path: instance(row) + "/logs/neo4j.log" },
  { name: "debug.log", path: instance(row) + "/logs/debug.log" },
]
function initialize(row) {
  const root = instance(row)
  const config = root + "/conf/neo4j.conf"
  files.set(config, [
    "# Isolated Neo4j " + row.version + " visual fixture",
    "server.default_listen_address=127.0.0.1",
    "server.http.listen_address=:17474",
    "server.bolt.listen_address=:17687",
    "server.directories.data=" + root + "/data",
    "server.directories.logs=" + root + "/logs",
    "server.directories.import=" + root + "/import",
    "server.directories.plugins=" + root + "/plugins",
  ].join("\n") + "\n")
  const logs = logPaths(row)
  files.set(logs[0].path, "Neo4j Bootstrap fixture " + row.version + " ready\n")
  files.set(logs[1].path, "")
  files.set(logs[2].path, "INFO  Neo4j Browser available at http://127.0.0.1:17474\n")
  return config
}
export const fs = {
  async existsSync(name) { record.fileChecks.push(name); return files.has(name) },
  async readFile(name) {
    record.fileReads.push(name)
    if (!files.has(name)) throw Error("Unexpected file read " + name)
    return files.get(name)
  },
  writeFile: readonly, stat: readonly,
}
export class FileWatcher {
  constructor(name) { this.name = name; record.watchStarted.push(name) }
  close() { record.watchClosed.push(this.name) }
}

let sequence = 0
const handlers = new Map()
record.replyPort = (code, port) => {
  const entry = [...handlers].find(([_key, handler]) => handler.method === "portinfo")
  if (!entry) throw Error("No Neo4j port request pending")
  const [id, handler] = entry
  handler.done(id, { code, ...(port ? { data: { http: port } } : {}) })
}
function request(sensitive, channel, method, row) {
  if (channel !== "app-fork:neo4j" || !["initConfig", "getLogFiles", "portinfo"].includes(method) ||
      sensitive !== (method === "portinfo") || !row?.bin)
    throw Error("Unexpected IPC " + [sensitive, channel, method, row?.bin].join(" "))
  const id = "fixture-" + (++sequence)
  record.requests.push({ id, channel, method, sensitive, bin: row.bin })
  return { then(done) {
    handlers.set(id, { method, done })
    if (method === "initConfig")
      queueMicrotask(() => done(id, { code: 0, data: initialize(row) }))
    if (method === "getLogFiles")
      queueMicrotask(() => done(id, { code: 0, data: logPaths(row) }))
    return { catch() {} }
  } }
}
export default {
  off(id) { handlers.delete(id); record.closed.push(id) },
  send(...args) { return request(false, ...args) },
  sendSensitive(...args) { return request(true, ...args) },
  push: readonly, inspect: readonly, remove: readonly,
}
