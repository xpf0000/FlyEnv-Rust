import { getCurrentInstance, h, ref } from "vue"
import { AppStore } from "./common-adapters.mjs"
import { AppModuleTab } from "./src/render/core/Module"
import PoperFix from "./src/render/core/directive/PoperFix"
import { ProjectSetup } from "./src/render/components/Host/CreateProject/project"
import Nodejs from "./src/render/components/Nodejs/Index.vue"
import Python from "./src/render/components/Python/Index.vue"
import GoLang from "./src/render/components/GoLang/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    AppStore().config.setup.theme = document.documentElement.className
    getCurrentInstance().appContext.app.use(PoperFix)
    window.tabs = AppModuleTab
    window.projects = ProjectSetup
    window.Server.UserHome = "/private/tmp/flyenv-language/home"
    window.Server.Proxy = { https_proxy: "http://127.0.0.1:3128" }
    const pages = { node: Nodejs, python: Python, golang: GoLang }
    const selected = ref("node")
    window.visitModule = id => { selected.value = id }
    return () => h(pages[selected.value])
  },
}
