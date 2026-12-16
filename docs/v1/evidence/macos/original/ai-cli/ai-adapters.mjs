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
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() { throw Error("offline") } }
export function VueExtend(component, data) {
  const vm = createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
  vm.config.globalProperties.$t = I18nT
  return vm
}
const packs=import.meta.glob("./src/lang/{en,zh}/{base,common,menu,conf,log,host,service,util,versionmanager,mcp,skills,claude-code,codex,kimi,opencode,copilot-cli,antigravity}.json",{eager:true,import:"default"})
export function I18nT(key, params={}) {
 const [group,...parts]=key.split(".")
 const name=({claudeCode:"claude-code",openCode:"opencode",copilotCli:"copilot-cli"})[group]||group
 const pack=packs["./src/lang/"+document.documentElement.lang+"/"+name+".json"]
 const text=parts.reduce((v,k)=>v?.[k],pack)??translate(key)
 return text.replace(/\{(\w+)\}/g,(whole,n)=>params[n]??whole)
}
const query=new URLSearchParams(location.search)
const flag=query.get("module")
const store=reactive(baseStore())
store.currentPage="/"+flag
store.config.setup.common={showItem:{}}
store.config.setup.proxy={on:false}
export const AppStore=()=>store
export { BrewStore } from "./fixture-adapters.mjs"
const block=()=>{throw Error("Outside offline capture")}
export const app={getPath:block},md={render:block},clipboard={writeText:block},shell={openPath:block,openExternal:block,showItemInFolder:block},dialog={showOpenDialog:block,showSaveDialog:block}
export class FileWatcher { close(){} }
const groups={kimi:["config.toml","tui.toml","mcp.json"],claudeCode:["settings.json","settings.local.json"],codex:["config.toml","auth.json"],openCode:["opencode.jsonc"],antigravity:["settings.json","mcp_config.json"],copilotCli:["config.json","mcp-config.json"]}
const files=new Map()
const log=fixtureRoot+"/logs/preview.log"
files.set(log,"2026-01-01 10:00:00 INFO Session opened\n2026-01-01 10:01:00 INFO Session closed\n")
function configs(id){
 return Object.fromEntries(groups[id].map(name=>{
  const path=fixtureRoot+"/"+id+"/"+name
  files.set(path,name.endsWith(".toml")?'model = "preview"\n':'{\n  "model": "preview"\n}\n')
  return [name,path]
 }))
}
export const fs={
 async existsSync(p){return files.has(p)},
 async readFile(p){if(!files.has(p))block();return files.get(p)},
 async stat(p){if(!files.has(p))block();return {size:files.get(p).length}},writeFile:block
}
let sequence=0
const probe=window.aiProbe={requests:[],installed:query.get("empty")!=="1"}
export default {
 off(){},
 send(channel,method){
  const id=channel.split(":")[1]
  if(channel!=="app-fork:"+id || !Object.hasOwn(groups,id))block()
  const key="fixture-"+(++sequence)
  const data={
   checkInstalled:{installed:probe.installed,version:probe.installed?"1.2.3":""},
   getConfigPath:configs(id),
   getLogFiles:[{name:"preview",path:log}],
   listSessions:[0,1,2].map(i=>({id:"session-00"+(i+1),title:["Review changes","Project overview","Test report"][i],lastPrompt:"Summarize recent changes",workDir:"/demo/"+(i===2?"library":"project"),updatedAt:"2026-01-01T10:00:00.000Z"})),
   listMcp:[{name:"preview",type:id==="openCode"?"remote":"http",commandOrUrl:"https://example.invalid/mcp",scope:id==="antigravity"?"shared":id==="openCode"?"global":"user"}],
   listPlugins:[{pluginId:"sample@demo",name:"Sample",description:"Project review tools",marketplaceName:"demo",installCount:42,installed:true,enabled:true}],
   openSkillsDir:fixtureRoot+"/skills",
   listMarketplaces:[{name:"demo",source:"preview"}],
   listSkills:[{name:"review",description:"Review project changes",path:fixtureRoot+"/skills/review/SKILL.md",builtin:false,enabled:true}],
   listProviders:[{id:"demo",name:"demo",type:"api"}],
   getStats:[{title:"OVERVIEW",rows:[{label:"Sessions",value:"3"},{label:"Messages",value:"24"}]}]
  }
  if(!Object.hasOwn(data,method))throw Error("Unexpected action "+method)
  probe.requests.push([id,method])
  return {key,then(done){queueMicrotask(()=>done(key,{code:0,data:data[method]}));return {catch(){}}}}
 },
 push:block,inspect:block,remove:block
}
