import { getCurrentInstance, h } from "vue"
import { AppStore, serviceDirectory } from "./bun-deno-adapters.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import Neo4j from "./src/render/components/Neo4j/Index.vue"
import Neo4jAside from "./src/render/components/Neo4j/aside.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    window.Server.Neo4jDir = serviceDirectory
    window.Server.BrewCellar = "/visual/Cellar"
    window.Server.MacPorts = "/visual/ports"
    AppStore().config.setup.theme = query.get("theme")
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(PoperFix)
    // The aside setup registers the real Java watcher and lifecycle extensions.
    return () => [h(Neo4jAside), h(Neo4j)]
  },
}
