import { getCurrentInstance, h } from "vue"
import { AppStore } from "./common-adapters.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import Nodejs from "./src/render/components/Nodejs/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    AppStore().config.setup.theme = document.documentElement.className
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(PoperFix)
    window.Server.UserHome = "/private/tmp/flyenv-node-fixture"
    return () => h(Nodejs)
  },
}
