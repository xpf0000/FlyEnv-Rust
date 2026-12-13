import { getCurrentInstance, h, reactive } from "vue"
import { createPinia } from "pinia"
import { AppStore } from "./common-adapters.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import Nodejs from "./src/render/components/Nodejs/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    const store = AppStore()
    store.config.setup = reactive({ theme: query.get("theme"), currentNodeTool: "default" })
    store.saveConfig = () => record.tools.push(store.config.setup.currentNodeTool)
    Object.assign(window.Server, {
      UserHome: "/private/tmp/node-versions/home",
      AppDir: "/private/tmp/node-versions/app",
      isArmArch: true, BrewCellar: "/private/tmp/node-versions/Cellar", MacPorts: true,
      Proxy: { https_proxy: "http://127.0.0.1:3128" },
    })
    localStorage.clear()
    getCurrentInstance().appContext.app.use(createPinia()).use(PoperFix)
    return () => h(Nodejs)
  },
}
