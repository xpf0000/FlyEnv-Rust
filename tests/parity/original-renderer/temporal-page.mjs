import { getCurrentInstance, h } from "vue"
import { AppStore } from "./bun-deno-adapters.mjs"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import Temporal from "./src/render/components/Temporal/Index.vue"
import TemporalCli from "./src/render/components/TemporalCli/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    window.Server.BaseDir = fixtureRoot + "/server"
    window.Server.BrewCellar = "/visual/Cellar"
    window.Server.MacPorts = "/visual/ports"
    AppStore().config.setup.theme = query.get("theme")
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(query.get("module") === "temporal-cli" ? TemporalCli : Temporal)
  },
}
