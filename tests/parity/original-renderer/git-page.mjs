import { getCurrentInstance, h, ref } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import Git from "./src/render/components/Git/Index.vue"
import { AppStore } from "./bun-deno-adapters.mjs"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    AppStore().config.setup.theme = document.documentElement.className
    if (query.get("managers") !== "missing") {
      window.Server.BrewCellar = "/opt/homebrew/Cellar"
      window.Server.MacPorts = "/opt/local/bin/port"
    }
    if (query.get("proxy")) window.Server.Proxy = { https_proxy: "http://example.invalid:8888" }
    window.openUrl = url => { window.gitFixture.link = url }
    getCurrentInstance().appContext.app.use(PoperFix)
    const shown = ref(true)
    window.showGit = value => { shown.value = value }
    return () => shown.value ? h(Git) : h("div", { class: "main-right-panel" })
  }
}
