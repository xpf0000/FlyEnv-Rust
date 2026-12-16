import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { fixtureRoot, templates } from "./bun-deno-profiles.mjs"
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
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export function VueExtend(component, data) {
  const vm = createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
  vm.config.globalProperties.$t = I18nT
  return vm
}
const packs = import.meta.glob("./src/lang/{en,zh}/{conf,log,util,service,versionmanager,host,setup,menu}.json", {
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
if (flag !== "cliproxyapi") throw Error("Unexpected module")
const empty = query.get("empty") === "1"
const record = window.cliproxyapiProbe = {
  requests: [], closed: [], serviceActions: [], commands: [], files: [], opens: [], errors: [],
  catalogs: [],
}
window.addEventListener("unhandledrejection", e => record.errors.push(String(e.reason)))
const installed = reactive(empty ? [] : ["6.9.2","6.9.1"].map((version,index) => {
  const path = index ? "/opt/homebrew/bin" : fixtureRoot + "/app/cliproxyapi/" + version
  return { path, version, bin: path + (index ? "/cliproxyapi" : "/cli-proxy-api"), enable: true, run: false, running: false, typeFlag: flag }
}))
const readonly = () => { throw Error("Unexpected action in cliproxyapi fixture") }
const versions = ["6.9.2","6.9.1","6.9.0","6.8.9","6.8.8"].map((version,index)=>{
  const url = "https://github.com/router-for-me/CLIProxyAPI/releases/download/v"+version+"/CLIProxyAPI_"+version+"_darwin_arm64.tar.gz"
  return {version,url,name:"CLIProxyAPI-"+version,installed:!empty && !index,downloaded:!empty && !index,
    copyCommand:readonly, fetchCommand:()=>url}
})
const state = reactive({ installed,
  static:versions, staticFetching:false, brewFetching:false,
  brew:[{name:flag,version:"6.9.1",installed:!empty}],
  fetchStatic(){record.catalogs.push("static")},
  async fetchBrew(){record.catalogs.push("brew");return true},
  fetchPort:readonly, fetchSdkman:readonly,
 isService: true, installedFetched: true, async fetchInstalled() { this.installedFetched = true } })
const app = reactive(baseStore())
app.envIndex = 1
app.versionInitiated = true
app.currentPage = "/cliproxyapi"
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
const root = fixtureRoot + "/server/cliproxyapi"
const lang=query.get("lang")
const yaml=root+"/config.yaml"
const env=root+"/cliproxyapi.env"
const tmpl=fixtureRoot+"/static/tmpl/cliproxyapi"+(lang==="zh"?".zh":"")+".yaml"
const log=root+"/cliproxyapi-6.9.2-start-"
const files=new Map([[tmpl,templates[lang]]])
if(!empty) {
  files.set(log+"out.log","CLIProxyAPI ready on 127.0.0.1:8317\n")
  files.set(log+"error.log","CLIProxyAPI fixture: example log entry\n")
}
record.changePort=()=>files.set(yaml,templates[lang].replace("port: 8317","port: 18317"))
export const fs={
  async existsSync(path){return files.has(path)},
  async readFile(path){
    if(!files.has(path)) throw Error("Unexpected path "+path)
    record.files.push(path)
    return files.get(path)
  },
  writeFile:readonly,stat:readonly,
}
export class FileWatcher {
  constructor(path){if(![log+"out.log",log+"error.log"].includes(path))throw Error("Unexpected watcher")}
  close(){}
}
export default {
  off(id){record.closed.push(id)},
  send(channel,method,...args){
    if(channel!=="app-fork:cliproxyapi" || method!=="initConfig" || args.length) throw Error("Unexpected IPC "+[channel,method])
    record.requests.push(method)
    const key="fixture-"+record.requests.length
    if(!files.has(yaml)){
      files.set(yaml,templates[lang])
      files.set(root+"/config.default.yaml",templates[lang])
    }
    if(!files.has(env))files.set(env,templates.env)
    return {key,then(done){queueMicrotask(()=>done(key,{code:0,data:yaml}))}}
  },
  push:readonly,inspect:readonly,remove:readonly,
}
