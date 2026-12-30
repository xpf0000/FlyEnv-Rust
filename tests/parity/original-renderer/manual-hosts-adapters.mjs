// Only the IPC and application shell are fixtures. Hosts.vue, UnixHosts.ts,
// Editor.ts, their messages and the drawer use the pinned renderer.
import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { I18nT } from "./settings-adapters.mjs"
export { I18nT }
export const VueExtend = (component, data) => {
  const app = createApp(component, data).use(ElementPlus).component("yb-icon", Icon)
  app.config.globalProperties.$t = I18nT
  return app
}
export const nativeTheme = {shouldUseDarkColors: async () => document.documentElement.className === "dark"}
export const AppStore = () => ({
  editorConfig: {theme:"auto",fontSize:16,lineHeight:2},
  config:{setup:{theme:document.documentElement.className,lang:document.documentElement.lang,codeFont:"Menlo"}},
})
export const reactiveBind = reactive
export const shell = {showItemInFolder(path) {window.events.push(["reveal",path])}}
export const fs = {}
let text = "127.0.0.1     localhost\n# FlyEnv\n127.0.0.1     helper.invalid\n"
window.events = []
export default {
  off() {},
  send(route, module, method, ...args) {
    if (route !== "App-Node-FN" || module !== "host" || !["readHosts","replaceHosts"].includes(method)) throw Error(route)
    window.events.push([method,...args])
    const state = new URLSearchParams(location.search).get("state")
    const failure = method === "readHosts"
      ? state === "read" || (state === "reload" && window.events.length > 1)
      : state === "write"
    if (method === "replaceHosts" && !failure) text = args[0]
    return {then(callback) {
      const data = method === "readHosts" ? {content:text,digest:"test"} : true
      const result = failure ? {code:1,msg:"AppHelperError: write denied"} : {code:0,data}
      setTimeout(() => callback("fixture",result), 10)
    }}
  },
}
