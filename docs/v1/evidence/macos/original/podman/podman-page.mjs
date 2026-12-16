import "./src/render/components/YbBaseDialog/index.vue"
import { PodmanManager } from "./src/render/components/Podman/class/Podman"
import Podman from "./src/render/components/Podman/Index.vue"
import { getCurrentInstance, h } from "vue"
import { AppStore } from "./bun-deno-adapters.mjs"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    window.Server.Lang = query.get("lang")
    Object.assign(window.Server, {isMacOS:true,isArmArch:true,isLinux:false,isWindows:false,Cache:fixtureRoot+"/cache", BrewCellar:"/opt/homebrew/Cellar"})
    window.manager = PodmanManager
    window.Server.Static = fixtureRoot + "/static"
    window.Server.BaseDir = fixtureRoot + "/server"
    AppStore().config.setup.theme = query.get("theme")
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(Podman)
  },
}
