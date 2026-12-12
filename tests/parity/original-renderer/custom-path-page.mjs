import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import Nginx from "./src/render/components/Nginx/Index.vue"
import PHP from "./src/render/components/PHP/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    window.Server.DataDirectoryReady = true
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(query.get("flag") === "nginx" ? Nginx : PHP)
  },
}
