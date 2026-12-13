import { computed, createApp, reactive, ref } from "vue"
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
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { throw Error("Homebrew is outside ClickHouse visual capture") } }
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

export const serviceDirectory = "/private/tmp/flyenv-clickhouse/server/clickhouse"
const record = window.clickhouseProbe = {
  requests: [], closed: [], opens: [], copied: [], fileReads: [], fileChecks: [],
  watchStarted: [], watchClosed: [], catalogs: [], serviceActions: [],
}
const versions = ["26.11.19.9-stable", "26.10.30.10-stable", "26.9.54.4-stable", "26.8.64.6-lts", "26.3.77.6-lts"]
const appPath = "/private/tmp/flyenv-clickhouse/app"
const empty = new URLSearchParams(location.search).get("empty") === "1"
const installed = reactive((empty ? [] : versions.slice(0, 2)).map((tag, i) => {
  const path = (i ? "/opt/homebrew/Cellar/clickhouse/" : appPath + "/clickhouse-") + tag
  return { path, version: tag.split("-")[0], bin: path + "/clickhouse", enable: true, run: false, running: false, typeFlag: "clickhouse" }
}))
function onlineCatalog() {
  return versions.map((version, i) => {
    const url = "https://github.com/ClickHouse/ClickHouse/releases/download/v" + version + "/clickhouse-macos-aarch64"
    return { version, url, name: "ClickHouse-" + version, installed: !empty && !i, downloaded: !empty && !i,
      fetchCommand: () => url, copyCommand: () => record.copied.push(url) }
  })
}
const state = reactive({
  installed, staticFetching: false, isService: true, installedFetched: true,
  static: onlineCatalog(),
  fetchStatic() { record.catalogs.push("static"); this.static = onlineCatalog() },
  fetchBrew() { throw Error("ClickHouse must not fetch Homebrew") },
  fetchPort() { throw Error("ClickHouse must not fetch MacPorts") },
  fetchSdkman() { throw Error("ClickHouse must not fetch SDKMAN") },
})
const store = { LibUse: reactive({}), module(flag) {
  if (flag !== "clickhouse") throw Error("Unexpected module request: " + flag)
  return state
}, currentVersion: () => installed[0] }
const app = baseStore()
app.envIndex = 1
app.config.setup.alias = {}
app.config.server.clickhouse = { current: installed[0] }
export const AppStore = () => app
export const BrewStore = () => store
export const ServiceActionStore = { pathSeting: {}, allPath: [],
  isInEnv: row => row.bin === installed[1].bin, isInAppEnv: row => row.bin === installed[0].bin }
export const installedVersionNote = row => row.bin === installed[0].bin ? "Local" : ""
const readonly = () => { throw Error("Operation outside read-only ClickHouse visual capture") }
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
  currentVersion: ref(installed[0]), resetData: readonly, showCustomDir: readonly,
  serviceDo(name, row) {
    record.serviceActions.push([row.version, name])
    row.run = name !== "stop"
  },
})

const config = `<clickhouse>
    <logger>
        <level>information</level>
        <log>${serviceDirectory}/log/server.log</log>
        <errorlog>${serviceDirectory}/log/server.err.log</errorlog>
        <size>10M</size>
        <count>3</count>
    </logger>
    <http_port>8123</http_port>
    <tcp_port>9000</tcp_port>
    <listen_host>127.0.0.1</listen_host>
    <path>${serviceDirectory}/data/</path>
    <tmp_path>${serviceDirectory}/data/tmp/</tmp_path>
    <user_files_path>${serviceDirectory}/data/user_files/</user_files_path>
    <users_config>${serviceDirectory}/users.xml</users_config>
    <default_profile>default</default_profile>
</clickhouse>
`
const users = `<clickhouse>
    <profiles>
        <default/>
    </profiles>
    <users>
        <default>
            <password></password>
            <networks>
                <ip>::/0</ip>
            </networks>
            <profile>default</profile>
            <quota>default</quota>
        </default>
    </users>
    <quotas>
        <default/>
    </quotas>
</clickhouse>
`
const files = new Map(Object.entries({
  "config.xml": config, "config.xml.default": config,
  "users.xml": users, "users.xml.default": users,
  "log/server.log": "2026.12.14 00:00:00.000000 [ 42 ] {} <Information> Application: ClickHouse visual fixture\n2026.12.14 00:00:01.000000 [ 42 ] {} <Information> Application: Listening on http://127.0.0.1:8123\n",
  "log/server.err.log": "",
  "log/server.start.out.log": "ClickHouse visual fixture: processed configuration\n",
  "log/server.start.err.log": "ClickHouse visual fixture stderr\n",
  "ch-ui/log/ch-ui.start.out.log": "CH-UI visual fixture: server listening on 127.0.0.1:3488\n",
}).map(([key, value]) => [serviceDirectory + "/" + key, value]))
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
record.replyCHUI = code => {
  const entry = [...handlers].find(([_key, handler]) => handler.method === "openCHUI")
  if (!entry) throw Error("No CH-UI request pending")
  const [id, handler] = entry
  handler.done(id, { code, ...(code === 0 ? { data: { url: "http://127.0.0.1:3488" } } : {}),
    ...(code === 1 ? { msg: "CH-UI visual fixture failure" } : {}) })
}
export default {
  off(id) { handlers.delete(id); record.closed.push(id) },
  send(channel, method, ...args) {
    if (channel !== "app-fork:clickhouse" || !["initConfig", "openCHUI"].includes(method) || args.length)
      throw Error("Unexpected IPC " + [channel, method, ...args].join(" "))
    const id = "fixture-" + (++sequence)
    record.requests.push({ id, channel, method })
    return { then(done) {
      handlers.set(id, { method, done })
      if (method === "initConfig") queueMicrotask(() => done(id, { code: 0, data: serviceDirectory + "/config.xml" }))
      return { catch() {} }
    } }
  },
  push: readonly, inspect: readonly, remove: readonly,
}
