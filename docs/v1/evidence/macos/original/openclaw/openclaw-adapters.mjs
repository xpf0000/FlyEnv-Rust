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
export const homebrewUpgrade = {
  busy: false,
  catalogs: {},
  async loadCatalog() {
    throw Error("offline")
  },
}
export function VueExtend(component, data) {
  const vm = createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
  vm.config.globalProperties.$t = I18nT
  return vm
}
const packs = import.meta.glob(
  "./src/lang/{en,zh}/{base,common,menu,conf,log,host,service,util,versionmanager,mcp,skills,openclaw}.json",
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
const record = (window.openclawProbe = {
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
const root = fixtureRoot + "/.openclaw"
const configFile = root + "/openclaw.json"
const files = new Map([
  [configFile, JSON.stringify({
    gateway: { mode: "local", port: 18789 },
    agents: { defaults: { workspace: "~/projects" } },
  }, null, 2) + "\n"],
])
export const fs = {
  async existsSync(p) {
    return files.has(p)
  },
  async readFile(p) {
    if (!files.has(p)) block()
    record.files.push(p)
    return files.get(p)
  },
  async stat(p) {
    if (!files.has(p)) block()
    return { size: files.get(p).length }
  },
  writeFile: block,
}
export class FileWatcher {
  close() {}
}
function reply(method) {
  switch (method) {
    case "checkInstalled":
      return { installed: record.installed, version: record.installed ? "OpenClaw 2026.7.1-2" : "" }
    case "getGatewayStatus":
      return {
        isInstalled: !!record.gateway,
        isRunning: record.running,
        dashboard: record.gateway && !record.noDashboard ? "http://127.0.0.1:18789/" : "",
        configFile,
      }
    case "startGateway":
      record.running = !record.failGateway
      return true
    case "stopGateway":
      record.running = false
      return true
    default:
      throw Error("Unexpected method " + method)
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
    record.requests.push(channel === "app-fork:openclaw" ? [method, ...args] : [channel])
    return {
      key,
      then(done) {
        const finish = (data, code = 0) => queueMicrotask(() => done(key, { code, data }))
        if (channel === "app-fork:openclaw") {
          const data = reply(method)
          const respond = () => finish(data, method === "startGateway" && record.failGateway ? 1 : 0)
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
