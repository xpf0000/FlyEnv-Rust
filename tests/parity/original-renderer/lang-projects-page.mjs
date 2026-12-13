import { getCurrentInstance, h } from "vue"
import { AppStore } from "./common-adapters.mjs"
import { AppModuleTab } from "./src/render/core/Module"
import PoperFix from "./src/render/core/directive/PoperFix"
import Node from "./src/render/components/Nodejs/Index.vue"
import Python from "./src/render/components/Python/Index.vue"
import Go from "./src/render/components/GoLang/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    AppStore().config.setup.theme = document.documentElement.className
    getCurrentInstance().appContext.app.use(PoperFix)
    window.tabs = AppModuleTab
    return () => h(({ node: Node, python: Python, golang: Go })[query.get("language")])
  },
}
