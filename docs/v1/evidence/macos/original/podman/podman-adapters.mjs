import { computed, createApp, reactive, ref } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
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
export const homebrewUpgrade = {
  busy: false,
  catalogs: {},
  async loadCatalog() {
    throw Error("offline")
  },
}
export function VueExtend(component, data) {
  const vm = createApp(component, data).use(ElementPlus).use(PoperFix).component("YbIcon", Icon)
  vm.config.globalProperties.$t = I18nT
  return vm
}
const packs = import.meta.glob(
  "./src/lang/{en,zh}/{base,common,menu,conf,log,host,service,util,versionmanager,mcp,skills,podman,aside,app,php,mysql,nginx,redis,docker,mailpit,setup,apache,code}.json",
  { eager: true, import: "default" },
)
export function I18nT(key, params = {}) {
  const [group, ...parts] = key.split(".")
  const name = group
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + name + ".json"]
  const text = parts.reduce((v, k) => v?.[k], pack) ?? translate(key)
  return text.replace(/\{(\w+)\}/g, (whole, n) => params[n] ?? whole)
}
const query = new URLSearchParams(location.search)
const flag = query.get("module")
const store = reactive(baseStore())
store.currentPage = "/" + flag
store.config.setup.common = { showItem: {} }
store.config.setup.proxy = { on: false }
export const AppStore = () => store
export { BrewStore } from "./fixture-adapters.mjs"
const block = () => {
  throw Error("Outside offline capture")
}
import MarkdownIt from "markdown-it"
store.versionInitiated = true
const record = (window.podmanProbe = {
  requests: [],
  commands: [],
  opens: [],
  files: [],
  errors: [],
  installed: false,
  running: false,
})
window.addEventListener("unhandledrejection", (e) => record.errors.push(String(e.reason)))
const open = async (name) => {
  record.opens.push(name)
}
export const app = { getPath: async (key) => (key === "home" ? fixtureRoot : block()) }
export const md = new MarkdownIt()
export const clipboard = { writeText: block }
export const shell = { openPath: open, openExternal: open, showItemInFolder: open }
export const dialog = { showOpenDialog: block, showSaveDialog: block }
store.envIndex = 0
window.setBrew = enabled => { store.envIndex = Number(enabled) }
Object.assign(record, { version:"6.1.2", empty:true, compose:false, storage:[], writes:[] })
const machineName = "podman-machine-default"
const machine = (name, State) => ({
  name, isDefault: name === machineName,
  info: {
    Name:name, State, Resources:{CPUs:4,Memory:4096,DiskSize:100},Rootful:false,
    UserModeNetworking:true,Rosetta:true,Created:"2026-01-01 09:00:00", LastUp:"2026-01-03 12:00:00",
    SSHConfig:{IdentityPath:fixtureRoot+"/id_ed25519",RemoteUsername:"core",Port:55231},
    ConnectionInfo:{PodmanSocket:{Path:"/tmp/podman.sock"}}
  }
})
const images = ["alpine:3.20","httpd:2.4"].map((name,i)=>({
  id:String(i+1).repeat(64), name:["docker.io/library/"+name], size:[8192000,143360000][i],
  created:"2026-01-0"+(i+1)+" 09:00:00", connection:{name:machineName,uri:"ssh://core@127.0.0.1:55231/run/user/1000/podman/podman.sock"}
}))
const container = ["preview-job","preview-web"].map((name,i)=>({
  id:String(i+3).repeat(64),machineName,name:[name],run:!!i,Image:images[i].name[0],ImageID:images[i].id,
  Mounts:[],Networks:["podman"],command:i?["httpd-foreground"]:["sleep","30"],
  Ports:i?[{container_port:80,host_ip:"127.0.0.1",host_port:8080,protocol:"tcp",range:1}]:[]
}))
const compose = ["Preview","Tools"].map((name,i)=>({
  id:"compose-"+i,name,flag:name.toLowerCase(),paths:[fixtureRoot+"/"+name.toLowerCase()+"/compose.yaml"],comment:i?"Worker":"Website"
}))
export async function StorageGetAsync(key){
  record.storage.push(key)
  if(key==="flyenv-podman-compose-list")return structuredClone(compose)
  if(key==="flyenv-podman-image-version")return {alpine:["3.20","latest"],httpd:["2.4","latest"]}
  if(key.startsWith("flyenv-podman-image-"))return ["latest","stable"]
  throw Error("cache miss")
}
export async function StorageSetAsync(...args){record.writes.push(args)}
export const fs = {
  async subdir(){return []},
  async mkdirp(dir){record.files.push([dir])},
  async existsSync(p){return p.endsWith("compose.yaml")},
  async copyFile(...args){record.files.push(args)},
  async chmod(...args){record.files.push(args)},
  async readFile(p){record.files.push(p);return "services:\n  web:\n    image: httpd:2.4\n"},
  async stat(){return {size:38}},
  writeFile:block, remove:block,
}
export class FileWatcher {close() {}}
function reply(method,[a,b]){
  switch(method){
    case "podmanInit":return {version:record.installed?record.version:"", machine:record.empty?[]:[machine("lab","stopped"),machine(machineName,"running")]}
    case "checkIsComposeExists":return record.compose
    case "isComposeRunning":return b==="preview"
    case "fetchMachineInfo":return {info:machine(a,"running").info,images:structuredClone(images),container:structuredClone(container)}
    case "fetchContainerList":return structuredClone(container)
    case "fetchImageList":return structuredClone(images)
    case "fetchContainerInfo":return {Id:a,Name:"preview-web",Image:images[1].id,State:{Status:"running",Running:true,Pid:417,StartedAt:"2026-01-01T09:00:00Z",FinishedAt:"0001-01-01T00:00:00Z"},
    Created:"2026-01-01T09:00:00Z",NetworkSettings:{Ports:{"80/tcp":[{HostIp:"127.0.0.1",HostPort:"8080"}]},Networks:{podman:{IPAddress:"10.88.0.6"}}},
    HostConfig:{RestartPolicy:{Name:"no",MaximumRetryCount:0},NetworkMode:"bridge"},Path:"httpd-foreground",Args:[],
    Config:{Env:["LANG=C"],Image:images[1].name[0],ExposedPorts:{"80/tcp":{}},WorkingDir:"/usr/local/apache2"},Mounts:[]}
    case "machineInit":case "machineSet":case "machineRemove":case "machineStart":case "machineStop":case "imageRemove":case "containerStart":case "containerStop":return true
    case "composeImageVersion":return ["latest","stable"]
    default:throw Error("Unexpected method "+method)
  }
}
let seq = 0,
  print
export default {
  off() {},
  on(channel) {
    if (channel !== "NodePty:data:visual") block()
    return {
      then(done) {
        print = (s) => done(channel, s)
      },
    }
  },
  sendSensitive(channel, key, data) {
    if (channel !== "NodePty:write" || key !== "visual") block()
    record.commands.push(data)
    print(data)
    return { key: "write" }
  },
  send(channel, method, ...args) {
    const key = "fixture-" + ++seq
    record.requests.push(channel === "app-fork:podman" ? [method, ...args] : [channel])
    return {
      key,
      then(done) {
        const finish = (data, code = 0) => queueMicrotask(() => done(key, { code, data }))
        if (channel === "app-fork:podman") {
          const data = reply(method,args)
          const respond = () => finish(data, method === "checkIsComposeExists" && !record.compose ? 1 : 0)
          if (method === record.hold)
            record.resume = () => {
              record.hold = ""
              respond()
            }
          else respond()
        } else if (channel === "NodePty:init") finish("visual")
        else if (method === "visual" && channel === "NodePty:exec") {
          record.commands.push(...args[0])
          print(args[0].join("\r\n") + "\r\n")
          record.finish = () => {
            print("Done\r\n")
            finish(true)
          }
        } else if (method === "visual" && ["NodePty:resize", "NodePty:stop"].includes(channel))
          finish(true)
        else throw Error("Unexpected channel " + channel)
        return { catch() {} }
      },
    }
  },
  push: block,
  inspect: block,
  remove: block,
}
