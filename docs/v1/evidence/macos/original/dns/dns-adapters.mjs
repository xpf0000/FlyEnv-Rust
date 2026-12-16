import { ref } from "vue"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"
export { nativeTheme, dialog, shell } from "./fixture-adapters.mjs"

const dictionaries = import.meta.glob("./src/lang/{en,zh}/{host,service}.json", {
  eager: true, import: "default",
})
export function I18nT(key, params = {}) {
  const [group, ...fields] = key.split(".")
  const dict = dictionaries["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  const text = fields.reduce((obj, part) => obj?.[part], dict) ?? translate(key)
  return text.replace(/\{(\w+)\}/g, (all, name) => params[name] ?? all)
}

const state = { installed: [], isService: false }
const tab = ref(0)
export const AppModuleSetup = () => ({ tab })
export const AppStore = () => ({ ...baseStore(), hosts: [] })
export const BrewStore = () => ({ module: () => state, currentVersion: () => undefined })
export const AppServiceModule = {}
export const AsideSetup = () => ({
  showItem: ref(true), currentPage: ref("/dns"), serviceDisabled: ref(false), stopNav() {},
})
export const ip = {
  async addressList() {
    return [
      { ip: "192.168.1.20", isVirtual: false, name: "en0", priority: 100 },
      { ip: "10.0.0.3", isVirtual: true, name: "utun4", priority: 90 },
    ]
  },
}

export const uuid = () => crypto.randomUUID()
export const MessageError = message => { throw Error(message) }
export const MessageSuccess = message => { window.success = message }
const filenames = ["/service-proof/dns/dns.json", "/service-proof/dns/dns.default.json"]
function defaults() {
  return JSON.stringify({
    resolveServer: document.documentElement.lang === "zh"
      ? ["223.5.5.5", "119.29.29.29", "180.76.76.76", "114.114.114.119"]
      : ["1.1.1.1", "1.0.0.1", "8.8.8.8", "8.8.4.4"],
    resolveIP: { "phpmyadmin.test": "127.0.0.1" },
    bind: "0.0.0.0",
  }, null, 2)
}
export const fs = {
  async existsSync(file) { return filenames.includes(file) },
  async readFile(file) {
    if (!filenames.includes(file)) throw Error(file)
    return file === filenames[0] ? (window.currentConfig ?? defaults()) : defaults()
  },
  async writeFile(file, content) {
    if (file !== filenames[0]) throw Error(file)
    window.currentConfig = content
  },
}

let listener
export default {
  on(key) {
    if (key !== "App_DNS_Log") throw Error(key)
    return { then(callback) { listener = row => callback(key, row) } }
  },
  send(owner, command) {
    if (owner !== "app-fork:dns" || !["startService","stopService","initAppHosts","initConfig"].includes(command))
      throw Error(owner + " " + command)
    return { then(callback) { queueMicrotask(() => callback(command, { code: 0 })) } }
  },
  off() {},
}
window.emitAnswers = () => {
  listener({ host: "example.com", ip: "192.0.2.42", ttl: 300 })
  listener({ host: "phpmyadmin.test", ip: "127.0.0.1", ttl: 60 })
  listener({ host: "shop.test", ip: "192.168.1.20", ttl: 60 })
}
