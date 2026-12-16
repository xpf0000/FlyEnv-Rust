import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { AppModuleSetup } from "./src/render/core/Module"
export { nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
const license = reactive({ isActive: false })
export const SetupStore = () => license
export const SdkmanSetup = {}
export const BrewSetup = {}
export const MacPortsSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { readonly() } }
export function VueExtend(component, data) {
  const vm = createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
  vm.config.globalProperties.$t = I18nT
  return vm
}
const packs = import.meta.glob("./src/lang/{en,zh}/{n8n,log,util,service,versionmanager,host,setup,menu}.json", {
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
if (flag !== "n8n") throw Error("Unexpected module")
const empty = query.get("empty") === "1"
const record = window.n8nProbe = {
  requests: [], closed: [], serviceActions: [], commands: [], files: [], opens: [], errors: [],
  noUsers: false, noVersions: false, hold: false,
}
window.addEventListener("unhandledrejection", e => record.errors.push(String(e.reason)))
const installed = reactive(empty ? [] : ["2.2.1","2.1.0"].map((version,index) => {
  const path = index ? "/usr/local/bin" : "/opt/homebrew/bin"
  return { path, version, bin: path + "/n8n", enable: true, run: false, running: false, typeFlag: flag }
}))
const readonly = () => { throw Error("Unexpected action in n8n fixture") }
const state = reactive({ installed, isService: true, installedFetched: true, async fetchInstalled() { this.installedFetched = true } })
const app = reactive(baseStore())
app.envIndex = 1
app.versionInitiated = true
app.currentPage = "/n8n"
app.config.server[flag] = { current: installed[0] }
app.config.setup.common = { showItem: {} }
app.config.setup.proxy = { on: false }
app.config.setup.alias = {}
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
  isInEnv: row => row?.bin === installed[0]?.bin, isInAppEnv: () => false }
export const installedVersionNote = row => ""
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = readonly
export const homebrewDelete = readonly
export const versionDelete = readonly
export const staticVersionDel = readonly
export const AsyncComponentShow = readonly
export const clipboard = { writeText(text) { readonly() } }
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
  currentPage: ref(app.currentPage), showItem: ref(true), serviceFetching: computed(()=>!!installed[0]?.running),
  serviceRunning: computed(() => !!installed[0]?.run), serviceDisabled: computed(()=>!installed.length || installed[0].running),
  serviceDisabledTooltip: ref(""), groupDo: readonly, switchChange: readonly, nav: readonly, stopNav: readonly,
})
export const dialog = { showOpenDialog: readonly, showSaveDialog: readonly }
export const shell = { openPath: readonly, showItemInFolder: readonly, async openExternal(name) { record.opens.push(name) } }
const root = fixtureRoot + "/server/n8n"
const env = "N8N_PORT=5678\nN8N_HOST=127.0.0.1\nN8N_PROTOCOL=http\nN8N_PATH=/\nDB_TYPE=sqlite\nN8N_LOG_LEVEL=info\nN8N_LOG_OUTPUT=console\n"
const log = root + "/n8n-2.2.1-start-out.log"
const files = new Map([[root+"/n8n.env",env], [root+"/n8n.env.default",env], [log,"n8n ready on 127.0.0.1, port 5678\nVersion: 2.2.1\n"]])
export const fs = {
  async existsSync(path) { return files.has(path) },
  async readFile(path) {
    if (!files.has(path)) throw Error("Unexpected path")
    record.files.push(path)
    return files.get(path)
  },
  writeFile: readonly, stat: readonly,
}
export class FileWatcher {
  constructor(path) { if(path !== log) throw Error("Unexpected watcher") }
  close() {}
}
const users = ["owner","admin","member"].map((role, i) => ({
  id: String(i), email: role+"@example.invalid", firstName: ["Alex", "Casey", "Morgan"][i], lastName: "Demo",
  roleSlug: "global:"+role, disabled: +(i===1), isPending:+(i===2),
}))
const versions = ["2.3.0","2.2.1","2.2.0","2.1.0","2.0.0"].map(version => ({
  version, mVersion:version.split(".").slice(0,2).join("."), url:"https://www.npmjs.com/package/n8n/v/"+version,
}))
let seq = 0, print
export default {
  off(id) { record.closed.push(id) },
  on(channel) {
    if (channel !== "NodePty:data:visual") throw Error("Unexpected signal "+channel)
    return { then(done) { print = s => done(channel,s) } }
  },
  send(channel,method,input) {
    const key="fixture-"+(++seq)
    record.requests.push(channel === "app-fork:n8n" ? method : channel)
    return { key, then(done) {
      const finish = data => queueMicrotask(()=>done(key,{code:0,data}))
      if (channel === "app-fork:n8n") {
        if (method === "fetchAllOnlineVersion") {
          if (record.hold) record.release = () => finish(versions)
          else finish(record.noVersions ? [] : versions)
        } else if (method === "getDataDir") finish({path: fixtureRoot+"/.n8n"})
        else if (method === "scanDataDir") finish([fixtureRoot+"/.n8n",root+"/.n8n"])
        else if (method === "userList") finish(record.noUsers ? [] : structuredClone(users))
        else throw Error("Unexpected method "+method)
      } else if (channel === "NodePty:init") finish("visual")
      else if (method === "visual" && channel === "NodePty:exec" && input.length === 1 && input[0] === "npm install -g n8n@2.3.0") {
        record.commands.push(input[0])
        print(input[0]+"\r\n")
        record.finish = () => { print("Done\r\n"); finish(true) }
      } else if (method === "visual" && ["NodePty:resize", "NodePty:stop"].includes(channel)) finish(true)
      else throw Error("Unexpected channel "+channel)
      return { catch(){} }
    } }
  },
  push: readonly, inspect: readonly, remove: readonly,
}
