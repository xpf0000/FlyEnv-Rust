import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent"
import { I18nT as translate } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}

const packs = import.meta.glob("./src/lang/{en,zh}/{host,base,php,setup,nodejs}.json", {
  eager: true,
  import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}
export function VueExtend(component, data) {
  const app = createApp(component, data).use(ElementPlus).use(PoperFix).component("YbIcon", Icon)
  app.config.globalProperties.$t = I18nT
  return app
}

const state = window.probe = { scans: [], commands: [], closed: [], visits: [], opened: [], handoffs: [] }
window.openHostPicker = async () => {
  const chooser = await import("./src/render/components/Host/CreateProject/new.vue")
  void AsyncComponentShow(chooser.default).then(data => state.handoffs.push(data))
}
const base = "/private/tmp/flyenv-language/"
const stores = {}
for (const [id, bin, versions] of [
  ["node", "node", ["24.14.0", "22.14.0"]],
  ["python", "python3", ["3.13.3", "3.12.9"]],
  ["golang", "go", ["1.24.1", "1.23.5"]],
]) {
  const rows = versions.map((version, i) => ({
    typeFlag: id, version, bin: base + id + "-" + version + "/bin/" + bin, enable: i === 0,
  }))
  const cached = id === "node"
  stores[id] = reactive({
    installed: cached ? rows : [], installedFetched: cached, fetchInstalleding: false,
    async fetchInstalled() {
      state.scans.push(id)
      this.fetchInstalleding = true
      await Promise.resolve()
      this.installed.push(...rows)
      this.installedFetched = true
      this.fetchInstalleding = false
    },
  })
}
export const BrewStore = () => ({ module: id => stores[id] })
export const dialog = {
  async showOpenDialog(options) {
    state.options = options
    return { canceled: false, filePaths: [base + "New Site"] }
  },
}
export const shell = {
  async openExternal(url) { state.visits.push(url) },
  async openPath(dir) { state.opened.push(dir) },
}

// The real XTerm sees a deterministic PTY transcript. No terminal is launched.
const listeners = new Map()
export default {
  on(key) { return { then(handler) { listeners.set(key, handler) } } },
  off(key) { listeners.delete(key); state.closed.push(key) },
  sendSensitive() { return { key: "input" } },
  send(key, ...args) {
    return { key, then(handler) {
      if (key === "NodePty:init") return handler(key, { code: 0, data: "fixture" })
      if (key === "NodePty:resize" || key === "NodePty:stop") return handler(key, { code: 0 })
      if (key === "NodePty:exec") {
        state.commands.push(args)
        const data = "NodePty:data:fixture"
        listeners.get(data)(data, "Creating project in /private/tmp/flyenv-language/New Site\r\n")
        handler(key, { code: 200 })
        window.finish = () => {
          listeners.get(data)(data, "Done\r\n")
          handler(key, true)
        }
        return
      }
      throw Error(key)
    } }
  },
}
