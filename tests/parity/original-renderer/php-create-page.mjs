import { getCurrentInstance, h } from "vue"
import { AppStore } from "./common-adapters.mjs"
import { AppModuleTab } from "./src/render/core/Module"
import PoperFix from "./src/render/core/directive/PoperFix"
import PHP from "./src/render/components/PHP/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    AppStore().config.setup.theme = document.documentElement.className
    getCurrentInstance().appContext.app.use(PoperFix)
    window.tabs = AppModuleTab
    window.Server.Proxy = { https_proxy: "http://127.0.0.1:3128" }
    return () => h(PHP)
  },
}
