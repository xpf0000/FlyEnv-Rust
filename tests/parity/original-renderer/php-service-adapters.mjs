import { reactive, createApp } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { AppStore, BrewStore as shared } from "./common-adapters.mjs"
import { I18nT as translate, ServiceActionStore } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export { Setup } from "./src/render/components/ServiceManager/setup"

const packs = import.meta.glob("./src/lang/{en,zh}/{host,php,versionmanager}.json", {
  eager: true,
  import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}
export const VueExtend = (component, data) =>
  createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
export class ModuleStaticItem {}
export class ModuleCustomer {}
export const MysqlStore = () => {
  throw Error("unmounted")
}
export const installedVersionNoteKey = (row) => row.bin
export const installedVersionNote = (row) => (row.num === 84 ? "CLI" : "")
export const setInstalledVersionNote = () => {
  throw Error("read-only")
}
const record = (window.record = { actions: [], scans: [], reads: [] })
const installed = ["8.4.23", "8.3.32"].map((version, i) => {
  const path = "/private/tmp/flyenv-php/php-" + version
  return {
    version,
    path,
    num: 84 - i,
    enable: true,
    typeFlag: "php",
    run: i === 1,
    running: false,
    bin: path + "/sbin/php-fpm",
    phpBin: path + "/bin/php",
    start() {
      return action(this, "start")
    },
    restart() {
      return action(this, "restart")
    },
    stop() {
      return action(this, "stop")
    },
  }
})
const pending = new Map()
function action(item, name) {
  record.actions.push([name, item.version])
  item.running = true
  return new Promise((resolve) => {
    pending.set(item.version, () => {
      item.run = name !== "stop"
      item.running = false
      pending.delete(item.version)
      resolve(true)
    })
  })
}
window.settled = (version) => pending.get(version)()
const data = reactive({
  installed,
  installedFetched: true,
  fetchInstalleding: false,
  isOnlyRunOne: false,
  async fetchInstalled(retry) {
    record.scans.push(retry)
  },
  static: installed.map(({ version }, i) => ({
    name: "PHP-" + version,
    version,
    installed: !i,
    url: "",
    fetchCommand: () => "offline PHP fixture",
  })),
  brew: [{ name: "php", version: "8.5.12", installed: false }],
  port: [{ name: "php84", version: "8.4.23", installed: false }],
})
window.addInvalid = () => {
  data.installed.push({
    path: "/private/tmp/invalid",
    bin: "/private/tmp/invalid/sbin/php-fpm",
    version: null,
    enable: false,
    error: "php-fpm: missing library",
    typeFlag: "php",
  })
}
window.dropInvalid = () => data.installed.pop()
export const BrewStore = () => ({
  ...shared(),
  module: (flag) => {
    if (flag !== "php") throw Error(flag)
    return data
  },
})
export function setupRows() {
  AppStore().config.setup.alias[installed[0].bin] = [{ name: "php84" }]
  ServiceActionStore.isInAppEnv = (row) => row.bin === installed[0].bin
  ServiceActionStore.isInEnv = (row) => row.bin === installed[1].bin
  ServiceActionStore.fetchPath = () => {
    ServiceActionStore.allPath = [installed[1].path + "/bin"]
  }
}

const files = {
  "php.ini":
    "[PHP]\nlog_errors = On\nerror_log = /private/tmp/flyenv-php/php-error.log\ndisplay_errors = Off\nmemory_limit = 128M\n",
  "php-fpm.conf":
    "[global]\npid = run/php-fpm.pid\nerror_log = log/php-fpm.log\n\n[www]\npm = dynamic\npm.max_children = 20\n",
  "php-error.log": "[12-Dec-2026 13:30:01] PHP Notice: fixture warning\n",
  "php-fpm.log": "[12-Dec-2026 13:30:01] NOTICE: ready to handle connections\n",
  "php-fpm-slow.log":
    "[12-Dec-2026 13:30:01] [pool www] script_filename = /private/tmp/flyenv-php/index.php\n",
}
files["php.ini.default"] = files["php.ini"]
export const fs = {
  async existsSync(file) {
    return !!files[file.split("/").pop()]
  },
  async readFile(file) {
    record.reads.push(file)
    const value = files[file.split("/").pop()]
    if (!value) throw Error(file)
    return value
  },
}
export class FileWatcher {
  close() {}
}
export default {
  off() {},
  send(channel, method, item) {
    if (channel !== "app-fork:php") throw Error(channel)
    if (!["getIniPath", "initCACertPEM", "getErrorLogPathFromIni"].includes(method)) throw Error(method)
    const data = item?.path + (method === "getIniPath" ? "/php.ini" : "/php-error.log")
    return {
      then(done) {
        queueMicrotask(() => done(method, { code: 0, data }))
      },
    }
  },
}
