import { createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import { Module } from "./src/render/core/Module/Module"
import { ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
import { LocalSetup } from "./src/render/components/VersionManager/local/setup"
export { fs, shell } from "./fixture-adapters.mjs"

const packs = import.meta.glob("./src/lang/{en,zh}/{host,versionmanager}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((v, part) => v?.[part], pack) ?? translate(key)
}
export function VueExtend(component, props) {
  const app = createApp(component, props)
  app.use(ElementPlus).use(PoperFix).component("YbIcon", Icon)
  app.config.globalProperties.$t = I18nT
  return app
}

const query = new URLSearchParams(location.search)
const flag = query.get("flag")
const initial = JSON.parse(query.get("dirs"))
const setup = reactive(initial ? { [flag]: { dirs: initial } } : {})
const record = window.record = { choices: [], saves: [], scans: [], errors: [], retries: 0 }
window.addEventListener("unhandledrejection", event => {
  record.errors.push(String(event.reason))
  event.preventDefault()
})
export const AppModuleSetup = () => ({tab:ref(flag === "nginx" ? 0 : 3), checkVersion() {}})
const state = reactive(new Module())
state.typeFlag = flag
state.isService = flag === "nginx"
state.installedFetched = true
const version = flag === "nginx" ? "1.27.4" : "2.8.7"
const path = "/opt/homebrew/Cellar/" + flag + "/" + version
const row = {version,path,bin:path + "/bin/" + flag,enable:true,typeFlag:flag}
state.installed = [{...row}]
const server = {[flag]:{current:row}}
const app = {
  config: {setup,server},
  serverCurrent: f => server[f],
  async saveConfig() {
    record.saves.push([...setup[flag].dirs])
    if (record.failSave) throw Error("fixture save rejected")
  },
}
export const AppStore = () => app
export const BrewStore = () => ({LibUse:{}, module:f=>{
  if (f !== flag) throw Error("Unexpected module " + f)
  return state
}})
export const dialog = {
  async showOpenDialog(options) {
    record.choices.push(options)
    if (!record.next) throw Error("fixture picker rejected")
    const result = record.next
    delete record.next
    return result
  },
}
let finish
export default {
  send(channel, method, modules, config) {
    if (channel !== "app-fork:version" || method !== "allInstalledVersions" || modules[0] !== flag)
      throw Error("Unexpected operation " + channel)
    record.scans.push([flag,config[flag].dirs])
    return {key:"scan",then(callback){finish = callback}}
  },
  off() {},
}
export async function ensureDataDirectoryReady() { record.retries++; return false }
window.proof = {
  status() { return [state.installedFetched,state.fetchInstalleding,!!LocalSetup.fetching[flag]] },
  finish(ok) {
    const next = setup[flag].dirs.at(0)
    const data = [{...row}]
    if (next) data.push({...row,path:next,bin:next + "/bin/" + flag})
    finish("scan",ok ? {code:0,data:{[flag]:data}} : {code:1,msg:"fixture scan failed"})
  },
}
function unavailable() { throw Error("Outside the custom path fixture") }
export class ModuleInstalledItem {
  constructor(item) { Object.assign(this,item) }
  start = unavailable
  stop = unavailable
  setEnv = unavailable
}
export const ModuleHomebrewItem = unavailable, ModuleStaticItem = unavailable,
  ModuleMacportsItem = unavailable, ModuleSdkmanItem = unavailable
export const brewInfo = unavailable, fetchVerion = unavailable, portInfo = unavailable, sdkmanInfo = unavailable
export const installedVersionNote = () => "", installedVersionNoteKey = row => row.bin
export const syncInstalledVersionNotes = async () => {}, loadInstalledVersionNotes = unavailable
export const setInstalledVersionNote = unavailable, MysqlStore = unavailable, MessageError = unavailable
export const StaticSetup = {}, BrewSetup = {}, MacPortsSetup = {}, SdkmanSetup = {}
ServiceActionStore.fetchPath = () => {}
ServiceActionStore.isInEnv = () => false
