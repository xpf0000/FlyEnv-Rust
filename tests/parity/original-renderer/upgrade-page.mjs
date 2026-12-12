import { getCurrentInstance, h } from "vue"
import { AppStore } from "./common-adapters.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import PHP from "./src/render/components/PHP/Index.vue"
export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang") || "en"
    document.documentElement.className = query.get("theme") || "light"
    AppStore().config.setup.theme = document.documentElement.className
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(PHP)
  },
}
