import { createApp } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent"
import { I18nT as translate } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}

const packs = import.meta.glob("./src/lang/{en,zh}/{host,php,setup,nodejs}.json", {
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

window.openHostPicker = async () => {
  const chooser = await import("./src/render/components/Host/CreateProject/new.vue")
  void AsyncComponentShow(chooser.default)
}
const base = "/private/tmp/flyenv-php/"
const installed = ["8.4.23", "8.3.32", "8.2.0"].map((version, i) => {
  const path = base + "php-" + version
  return {
    version, path, typeFlag: "php", enable: i !== 2,
    bin: path + "/sbin/php-fpm",
    // Deliberately distinct from the fallback to test both branches of CLI selection.
    phpBin: i === 0 ? path + "/bin/php84" : undefined,
  }
})
const composer = ["2.8.7", "2.7.9"].map(version => ({
  version, bin: base + "composer-" + version + "/composer.phar",
}))
const state = window.probe = { scans: [], commands: [], moves: [], writes: [], closed: [] }
export const BrewStore = () => ({
  module: id => ({
    installed: id === "php" ? installed : composer,
    async fetchInstalled() { state.scans.push(id) },
  }),
})
export const dialog = {
  async showOpenDialog(options) {
    state.options = options
    return { canceled: false, filePaths: [base + "New Site"] }
  },
}
export const fs = {
  async writeFile(...args) { state.writes.push(args) },
}

// The real terminal and project controller use these events. No shell is started.
const listeners = new Map()
export default {
  on(key) {
    return { then(handler) { listeners.set(key, handler) } }
  },
  off(key) { listeners.delete(key); state.closed.push(key) },
  sendSensitive() { return { key: "input" } },
  send(key, ...args) {
    return { key, then(handler) {
      if (key === "NodePty:init") return handler(key, { code: 0, data: "fixture" })
      if (key === "NodePty:resize" || key === "NodePty:stop") return handler(key, { code: 0 })
      if (key === "NodePty:exec") {
        state.commands.push(args)
        const data = "NodePty:data:fixture"
        listeners.get(data)(data, "Loading composer repositories with package information\r\n")
        handler(key, { code: 200 })
        window.finish = () => handler(key, { code: 0 })
        return
      }
      if (key === "app-fork:project") {
        state.moves.push(args)
        handler(key, { code: 200 })
        handler(key, state.conflict ? { code: 1, msg: "Project entry already exists: .env" } : { code: 0 })
        return
      }
      throw Error(key)
    } }
  },
}
