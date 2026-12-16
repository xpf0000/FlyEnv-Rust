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
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { record.catalogs.push("brew") } }
export function VueExtend(component, data) {
  const vm = createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
  vm.config.globalProperties.$t = I18nT
  return vm
}
const packs = import.meta.glob("./src/lang/{en,zh}/{util,service,versionmanager,host,setup,menu}.json", {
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
if (!["pure-ftpd", "ftp-srv"].includes(flag)) throw Error("Unexpected FTP fixture module")
const record = window.ftpProbe = {
  requests: [], closed: [], opens: [], copied: [], catalogs: [], files: [], edits: [],
  hold: false, rows: query.get("rows") === "1" ? [{user:"preview",pass:"DemoOnly12345678",dir:fixtureRoot+"/site"},{user:"editor",pass:"ExampleOnly12345",dir:fixtureRoot+"/site-two/public"}] : [], ready: false,
}
const installed = reactive(query.get("empty") === "1" ? [] :
  ["1.0.52", "1.0.51", ""].map((version,i) => {
    const path = fixtureRoot + (i === 0 ? "/Cellar/pure-ftpd/" + version : i === 1 ? "/ports" : "/invalid")
    return { path, version, bin: path + "/sbin/pure-ftpd", enable: !!version, run: false,
      running: false, typeFlag:"pure-ftpd", error:i===2 ? "Unrecognized version" : undefined }
  }))
const readonly = () => { throw Error("No external operation in FTP renderer") }
const action = (row, next) => {
  row.running = true
  return new Promise(resolve => {
    const end = () => {
      for (const r of installed) r.run = false
      row.run = next
      row.running = false
      resolve(true)
    }
    if (record.hold) record.finish = end
    else end()
  })
}
const current = () => installed.find(it => it.path === app.config.server["pure-ftpd"].current?.path)
const state = reactive({
  installed, isService:true, installedFetched:true, brewFetching:false,
  brew:[{name:"pure-ftpd",version:"1.0.52",installed:!!installed.length}],
  port:[{name:"pure-ftpd",version:"1.0.51",installed:!!installed.length,desc:"Pure-FTPd"}],
  portFetching:false, static:[], fetchPort:readonly, fetchBrew:readonly, fetchStatic:readonly, fetchSdkman:readonly,
  start(){ return action(current(),true) }, stop(){ return action(current(),false) },
})
const builtin=reactive({installed:[], isService:true})
const app=reactive(baseStore())
app.envIndex=1
app.versionInitiated=true
app.currentPage="/"+flag
app.config.server["pure-ftpd"]={current:installed[0]}
app.config.setup.common={showItem:{}}
app.config.setup.proxy={on:false}
app.UPDATE_SERVER_CURRENT=({data})=>{app.config.server["pure-ftpd"].current=data}
app.saveConfig=()=>{record.edits.push("version")}
export const AppStore = () => app
const LibUse=reactive({})
export const BrewStore=()=>({
  LibUse, module(id) {
    if (id==="pure-ftpd") return state
    if (id==="ftp-srv") return builtin
    throw Error("Unexpected module "+id)
  },currentVersion:current,
})
export const AppServiceModule = {}
export const AsideSetup = () => ({
  currentPage: ref(app.currentPage), showItem: ref(true), serviceFetching: computed(()=>!!current()?.running),
  serviceRunning: computed(() => !!current()?.run), serviceDisabled: computed(()=>!current() || current().running),
  serviceDisabledTooltip: ref(""), groupDo: readonly, switchChange: readonly, nav: readonly, stopNav: readonly,
})
export const ip={async addressList(){return [{ip:"192.0.2.11",isVirtual:true},{ip:"192.0.2.30",isVirtual:false}]}}
export const clipboard={writeText(text){record.copied.push(text)}}
export const dialog={async showOpenDialog(){return {canceled:false,filePaths:[fixtureRoot+"/site"]}}}
export const shell={openPath(name){record.opens.push(name)},showItemInFolder:readonly,openExternal:readonly}
const config=fixtureRoot+"/pure-ftpd/pure-ftpd.conf"
export const fs={
  async existsSync(path){return path===config || path===config+".default" || path===fixtureRoot+"/site"},
  async readFile(path){
    if (path!==config && path!==config+".default") throw Error("Unexpected configuration path")
    record.files.push(path)
    return "# Pure-FTPd visual fixture\nChrootEveryone yes\nNoAnonymous yes\nBind 127.0.0.1,21\n"
  },
  writeFile:readonly,stat:readonly,
}
export const homebrewDelete=readonly
export const versionDelete=readonly
export const staticVersionDel=readonly
let sequence=0
export default {
  off(id){ record.closed.push(id) },
  send(channel,method,input){
    if (channel!=="app-fork:"+flag) throw Error("Unexpected channel "+channel)
    const key="fixture-"+(++sequence)
    record.requests.push(method)
    return {key, then(done){
      const finish=data=>queueMicrotask(()=>done(key,{code:0,data}))
      if(method==="getPort") finish(21)
      else if(method==="getAllFtp"){record.ready=true;finish(structuredClone(record.rows))}
      else if(method==="addFtp"){
        record.rows=[input,...record.rows.filter(it=>it.user!==input.user)]
        finish(true)
      } else if(method==="delFtp"){ record.rows=record.rows.filter(it=>it.user!==input.user);finish(true) }
      else if(method==="startService" && record.hold) record.finish=()=>finish(true)
      else if(["startService","stopService"].includes(method)) finish(true)
      else throw Error("Unrecognized method "+method)
      return {catch(){}}
    }}
  },
  push:readonly,inspect:readonly,remove:readonly,
}
export const installedVersionNote = () => ""
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = readonly
export const ServiceActionStore = { pathSeting: {}, allPath: [], isInEnv:()=>false, isInAppEnv:()=>false }
