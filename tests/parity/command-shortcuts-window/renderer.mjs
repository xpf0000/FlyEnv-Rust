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
import Page from "./plugins/command-shortcuts/render/Index.vue"
import Item from "./plugins/command-shortcuts/render/aside.vue"

const params = new URLSearchParams(location.search)
document.documentElement.lang = params.get("lang")
document.documentElement.className = params.get("theme")
window.Server = { isWindows: false, isMacOS: true }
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
app.component("YbIcon", Icon)
app.mount("#app")

// Apply the same snapshot order as the original controller regression. The
// resulting view verifies post-save order, without simulating drag gestures.
const { CommandShortcutsManager: manager } = await import("./plugins/command-shortcuts/render/manager")
window.reverseCommands = () => {
  const folder = manager.folders[0]
  return manager.reorderCommands(folder.id, folder.commands.map((item) => item.id).reverse())
}
window.reverseFolders = () => manager.reorderFolders(manager.folders.map((item) => item.id).reverse())
