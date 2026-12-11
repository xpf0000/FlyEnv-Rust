import { ref, computed } from "vue"
import row from "./memcached-row.json"
import { AppStore as baseStore, I18nT as generic } from "./fixture-adapters.mjs"
const languages = import.meta.glob("./src/lang/en/{util,service}.json", {eager:true,import:"default"})
export function I18nT(key) {
  const [group,...parts] = key.split(".")
  return parts.reduce((value,k)=>value?.[k],languages["./src/lang/en/"+group+".json"]) ?? generic(key)
}
export const AppModuleSetup = () => ({tab:ref(0),checkVersion(){}})
export const AppStore = () => {const store=baseStore(); return {...store, config:{...store.config,server:{memcached:{current:row}}}}}
export const BrewStore = () => ({module:()=>({installed:[row],isService:true}),currentVersion:()=>row})
export const ServiceActionStore = {pathSeting:{},allPath:[],isInAppEnv:()=>false}
export const Setup = () => ({
  fetching:ref(false),appStore:AppStore(),versions:ref([row]),versionRunning:computed(()=>row.run),currentVersion:ref(row),
  editingNoteKey:ref(),editingNoteValue:ref(""),noteKey:v=>v.bin,getNote:()=>"",isInEnv:item=>item.inPath,isInAppEnv:()=>false,
})
export default {}
