import {reactive, computed} from "vue"
import enBase from "./src/lang/en/base.json"
import zhBase from "./src/lang/zh/base.json"
import enCommon from "./src/lang/en/common.json"
import zhCommon from "./src/lang/zh/common.json"

const query = new URLSearchParams(location.search)
const dictionaries = query.get("lang") === "zh" ? {base:zhBase, common:zhCommon} : {base:enBase, common:enCommon}
export const I18nT = (key) => key.split(".").reduce((value, part)=>value?.[part],dictionaries) ?? key
const requests = [], saves = [], actions = [], notices = []
const path = "/private/tmp/FlyEnv Example/站点-front-end-preview-with-a-long-directory-name"
const second = "/private/tmp/FlyEnv Example/second"
const file = "/private/tmp/FlyEnv Example/file.txt"
const missing = "/private/tmp/FlyEnv Example/missing"
const ports = { [path]: 43120, [second]: 43121 }
const persistedKey = "proof-http-serve-" + query.get("lang")
const state = reactive({
  httpServe: JSON.parse(localStorage.getItem(persistedKey) ?? "[]"),
  httpServeService: {},
  currentPage: "/httpserver",
  saveConfig() {
    saves.push(this.httpServe.slice())
    localStorage.setItem(persistedKey, JSON.stringify(this.httpServe))
  },
})
export const AppStore = () => state
export const EventBus = {}
export const AsideSetup = () => ({
  showItem: computed(() => true), currentPage: computed(() => state.currentPage),
  serviceRunning: computed(() => false), nav() {},
})
export const MessageError = (message) => notices.push(message)
let selection
let mounted
window.httpProbe = {
  path, second, file, missing, requests, saves, actions, notices, state,
  select(value) { selection = value },
  reset() { localStorage.removeItem(persistedKey) },
  setMounted() { mounted = true }, get mounted() { return mounted },
}
window.FlyEnvNodeAPI = {showFilePath(file) { return file.fixturePath }}
export const dialog = {
  async showOpenDialog(opts) {
    actions.push(["pick", opts])
    return selection ? { canceled: false, filePaths: [selection] } : { canceled:true,filePaths:[] }
  },
  async showSaveDialog(opts) {
    actions.push(["savePicker", opts])
    return { canceled: false, filePath: "/private/tmp/FlyEnv Example/qr.png" }
  },
}
export const fs = {
  async existsSync(path) { return path !== missing && [window.httpProbe.path,second,file].includes(path) },
  async stat(path) { return { isDirectory: path !== file } },
  async writeBufferBase64(file, PNG) {actions.push(["PNG",file,PNG.slice(0,24)])},
}
export const shell = {
  openPath(dir) { actions.push(["reveal",dir]) },
  openExternal(url) { actions.push(["external",url]) },
  showItemInFolder(file) { actions.push(["revealPNG",file]) },
}
const IPC = {
  send(command, directory) {
    requests.push([command, directory])
    const port = ports[directory];
    const host = ["localhost", "192.168.10.20", "10.15.16.17"].map(host => "http://" + host + ":" + port + "/")
    const info = command.endsWith("-run") ? { path: directory, port, host } : { path: directory }
    return { then: callback => Promise.resolve().then(()=>callback(requests.length.toString(), info)) }
  },
  off() {},
}
export default IPC
