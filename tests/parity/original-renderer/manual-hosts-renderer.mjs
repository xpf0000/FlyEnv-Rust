import { createApp, h } from "vue"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent.ts"
import { AppUI } from "./src/render/util/UI"
import Hosts from "./src/render/components/Host/Hosts.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
const theme = new URLSearchParams(location.search).get("theme")
document.documentElement.className = theme
document.documentElement.lang = theme === "dark" ? "zh" : "en"
window.Server = {isMacOS:true, isWindows:false, isLinux:false}
createApp({
  setup() {
    AppUI()
    return () => h(Symbols)
  },
}).mount("#app")
void AsyncComponentShow(Hosts)
