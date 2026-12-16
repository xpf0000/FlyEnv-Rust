import Tunnel from "./src/render/components/CloudflareTunnel/Index.vue"
import { getCurrentInstance, h } from "vue"
import { AppStore } from "./bun-deno-adapters.mjs"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import Cloudflared from "./src/render/components/Cloudflared/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    window.Server.Lang = query.get("lang")
    window.Server.Static = fixtureRoot + "/static"
    window.Server.BaseDir = fixtureRoot + "/server"
    window.Server.BrewCellar = "/visual/Cellar"
    window.Server.MacPorts = "/visual/ports"
    AppStore().config.setup.theme = query.get("theme")
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(query.get("tunnel") === "1" ? Tunnel : Cloudflared)
  },
}
