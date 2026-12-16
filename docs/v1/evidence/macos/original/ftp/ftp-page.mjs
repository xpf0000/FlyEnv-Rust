import Srv from "./src/render/components/FTPSRV/Index.vue"
import { getCurrentInstance, h } from "vue"
import { AppStore } from "./bun-deno-adapters.mjs"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import FTP from "./src/render/components/FTP/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    window.Server.Lang = query.get("lang")
    window.Server.Static = fixtureRoot + "/static"
    window.Server.BaseDir = fixtureRoot + "/server"
    window.Server.FTPDir = fixtureRoot + "/pure-ftpd"
    window.Server.BrewCellar = "/visual/Cellar"
    window.Server.MacPorts = "/visual/ports"
    AppStore().config.setup.theme = query.get("theme")
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(query.get("module") === "ftp-srv" ? Srv : FTP)
  },
}
