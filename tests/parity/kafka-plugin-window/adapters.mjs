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

import { KafkaT } from "./plugins/kafka/render/lang"
const flag = "kafka"
export const AppI18n = () => ({ global: { locale: document.documentElement.lang } })
export function reactiveBind(instance) {
  const obj = reactive(instance)
  for (const name of Object.getOwnPropertyNames(Object.getPrototypeOf(obj))) {
    if (name !== "constructor" && typeof obj[name] === "function") obj[name] = obj[name].bind(obj)
  }
  return obj
}

export const base = "/private/tmp/flyenv-kafka/server"
const folder = base + "/kafka/kafka-4.0.0/"
const path = folder + "config/server.properties"
const prefix = "/private/tmp/flyenv-kafka/app/kafka-4.0.0"
const installed = reactive([{
  path: prefix, bin: prefix + "/bin/kafka-server-start.sh", version: "4.0.0", typeFlag: flag,
  enable: true, run: false, running: false,
}])
const current = ref(installed[0])
const jdk = version => {
  const path = "/fixture/jdk-" + version
  return { path, version, bin: path + "/bin/java" }
}
const java = reactive({ installedFetched: true, installed: ["11.0.20", "17.0.9", "21.0.4"].map(jdk) })
const probe = window.probe = {
  errors: [], requests: [], reads: [], checks: [], watchers: [], closed: [], catalogs: 0,
  writes: [], topics: ["billing.events", "events-archive", "orders"],
  status(run, running = false) { Object.assign(installed[0], { run, running }) },
  selectVersion(enabled) { current.value = enabled ? installed[0] : undefined },
  available(enabled) { java.installed = (enabled ? ["11.0.20", "17.0.9", "21.0.4"] : ["11.0.20"]).map(jdk) },
  drop(name) { if (!files.delete(folder + name)) reject() },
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
  static: ["4.0.0", "3.9.0"].map((version, i) => ({
    version, url: "https://example.invalid/" + version, name: "kafka-" + version,
    installed: !i, downloaded: !i, fetchCommand: reject, copyCommand: reject,
  })),
  fetchStatic() { probe.catalogs++ },
  fetchBrew: reject, fetchPort: reject, fetchSdkman: reject,
})
const store = { LibUse: reactive({}), module(id) {
  if (id === "java") return java
  if (id !== flag) reject()
  return state
}, currentVersion: () => current.value }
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

const properties = `process.roles=broker,controller
node.id=1
controller.quorum.voters=1@127.0.0.1:9093
listeners=PLAINTEXT://127.0.0.1:9092,CONTROLLER://127.0.0.1:9093
advertised.listeners=PLAINTEXT://127.0.0.1:9092
controller.listener.names=CONTROLLER
log.dirs=${folder}data
offsets.topic.replication.factor=1
transaction.state.log.replication.factor=1
transaction.state.log.min.isr=1
`
const files = new Map([
  [path, properties],
  [folder + "config/server-default.properties", properties],
  [folder + "logs/server.log", "[2026-12-16 09:05:00] INFO Kafka Server started\n[2026-12-16 09:06:00] INFO Created topic orders\n"],
  [folder + "kafka-4.0.0-start-error.log", "ERROR Address already in use: 127.0.0.1:9092\n"],
  [folder + "kafka-4.0.0-start-out.log", "INFO KRaft controller starting\n"],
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
export async function StorageGetAsync(key) {
  if (key !== "flyenv-kafka-java-bindings") reject()
  return {}
}
export async function StorageSetAsync(key, data) {
  if (key !== "flyenv-kafka-java-bindings") reject()
  probe.writes.push(data)
}
export default {
  send(channel, method, version, javaHome, ...args) {
    if (channel !== "app-fork:kafka" || version.bin !== installed[0].bin) reject()
    const key = method + "-" + probe.requests.length
    probe.requests.push({ method, javaHome, args })
    const reply = (fn) => {
      const success = data => fn(key, { code: 0, data })
      if (method === "initConfig") return success(path)
      if (!java.installed.some(item => item.path === javaHome)) reject()
      if (probe.unavailable) return fn(key, { code: 1, msg: KafkaT("brokerUnavailable", { server: "127.0.0.1:9092" }) })
      if (method === "fetchTopics") return success(probe.topics)
      if (method === "createTopic") probe.topics.push(args[0])
      else if (method === "deleteTopic") probe.topics.splice(probe.topics.indexOf(args[0]), 1)
      else reject()
      success()
    }
    return { then(fn) {
      if (probe.defer) probe.release = () => { probe.defer = false; reply(fn) }
      else queueMicrotask(() => reply(fn))
    } }
  },
  off(key) { if (!probe.requests.some((r,i) => key === r.method + "-" + i)) reject() },
  push: reject, inspect: reject, remove: reject,
}
