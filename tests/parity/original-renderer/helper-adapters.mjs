import { reactive, createApp } from "vue"
import ElementPlus from "element-plus"
import transcript from "./helper-terminal.json"
export { I18nT, AppStore } from "./settings-adapters.mjs"
export const SetupStore = () => reactive({tab:"base"})
export const reactiveBind = reactive
export const VueExtend = (component,data) => createApp(component,data).use(ElementPlus)
export const MessageError = console.error, MessageSuccess = console.log
// The real XTerm receives two fixed frames through its original IPC paths.
// No shell, clipboard, authentication or system resources are connected.
const key = "fixture-pty"
const stream = "NodePty:data:" + key
let output
export const nativeTheme = { shouldUseDarkColors: async () => document.documentElement.className === "dark" }
export const terminalTrace = { writes: 0, sizes: [], copies: 0 }
export const clipboard = {
  writeText(text) {
    const platform = window.Server.isLinux ? "linux" : "macos"
    const { prompt, result } = transcript[platform]
    if (!text || !(prompt.startsWith(text) || result.trim().endsWith(text) ||
        (platform === "linux" && text === result.trim().slice(-5, -3)) ||
        (platform === "macos" && text === result.trim().slice(32, 64)) ||
        text === prompt + "\n" + result.trim())) throw Error("Wrong selected output")
    terminalTrace.lastCopy = text
    terminalTrace.copies++
  },
}
export default class Boundary {
  static busy = false
  static choiceActive = true
  static isInstalling() { return false }
  static on(route) {
    if (route !== stream) throw Error(route)
    return { then(fn) { output = fn } }
  }
  static sendSensitive(route, id) {
    if (route !== "NodePty:write" || id !== key) throw Error(route)
    terminalTrace.writes++
    return { key: "input" }
  }
  static send(route, id, size) {
    if (route === "NodePty:init") return {then(fn) { fn("init", { code:0, data:key }) }}
    if (route === "NodePty:resize" && id === key) {
      terminalTrace.sizes.push([size.cols, size.rows])
      return {then(fn) { fn("resize", { code:0 }) }}
    }
    if (route === "APP-FlyEnv-Helper-Install") return {key: "install", then() {}}
    if (route.endsWith("-Check")) return {then(fn) { fn("check", { code:1, reason:"helper_key_missing" }) }}
    if (route === "APP:FlyEnv-Helper-Terminal-Install" && id === key) return {then(fn) {
      const text = window.Server.isLinux ? transcript.linux : transcript.macos
      fn("install", {code:200, command:"fixture-only"})
      output(stream, text.prompt)
      window.finish = () => {
        output(stream, text.beforeResult + text.result)
        fn("install", {code:0})
      }
    }}
    throw Error(route)
  }
  static off(route) { if (route === stream) output = undefined }
  static syncHostsAfterInstall() {}
}

export const app = { setLoginItemSettings: async () => true }
export const dialog = {}, handleWriteHosts = async () => {}
