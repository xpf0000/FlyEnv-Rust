import { getCurrentInstance, h } from "vue"
import { AppStore, root } from "./bun-deno-adapters.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import MongoDB from "./src/render/components/MongoDB/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    window.Server.MongoDBDir = root
    window.Server.Static = "/static"
    AppStore().config.setup.theme = query.get("theme")
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(MongoDB)
  },
}
