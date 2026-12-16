// Keep Main.vue's component ancestry, original theme order and actual plugin
// sidebar item. Other navigation groups are outside this isolated route.
import { createApp, h } from "vue"
import ElementPlus, { ElAside, ElConfigProvider, ElContainer } from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import { loadElementPlusLocale } from "./src/lang/render"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import Client from "./plugins/frpc/render/Index.vue"
import ClientItem from "./plugins/frpc/render/aside.vue"
import Server from "./plugins/frps/render/Index.vue"
import ServerItem from "./plugins/frps/render/aside.vue"

import { editor } from "monaco-editor/esm/vs/editor/editor.api.js"
import { AppStore, base } from "./adapters.mjs"
import { flag, initialize } from "./adapters.mjs"
const [Page, Item] = flag === "frpc" ? [Client, ClientItem] : [Server, ServerItem]
import PoperFix from "./src/render/core/directive/PoperFix"
window.models = () => editor.getModels().map((model) => model.getValue())
const params = new URLSearchParams(location.search)
document.documentElement.lang = params.get("lang")
document.documentElement.className = params.get("theme")
initialize()
window.Server = {
  isWindows: false,
  isMacOS: true,
  BaseDir: base,
  BrewCellar: "/visual/Cellar",
  MacPorts: "/visual/ports",
}
AppStore().config.setup.theme = params.get("theme")
AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
const locale = await loadElementPlusLocale(document.documentElement.lang)
const sidebar = () =>
  h(ElAside, { width: "280px", class: innerWidth < 960 ? "aside fold" : "aside expanded" }, () =>
    h("div", { class: "aside-inner" }, h("ul", { class: "menu top-menu" }, [h(Item)])),
  )
const container = () =>
  h(ElContainer, { id: "container", class: "overflow-hidden h-screen" }, () => [sidebar(), h(Page)])
const app = createApp({ render: () => [h(Symbols), h(ElConfigProvider, { locale }, container)] })
app.config.errorHandler = (error) => window.probe.errors.push(String(error))
app.use(ElementPlus)
app.use(PoperFix)
app.component("YbIcon", Icon)
app.mount("#app")
