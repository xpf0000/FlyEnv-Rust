import { createApp, h } from "vue"
import ElementPlus, { ElAside, ElContainer } from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import { editor } from "monaco-editor/esm/vs/editor/editor.api.js"
import ServicePage from "@proof/service-page"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"

document.documentElement.className = "light"
document.documentElement.lang = "en"
window.Server = { isWindows: false, isMacOS: true, ApacheDir: "/apache-proof", BaseDir: new URLSearchParams(location.search).get("baseDir") || "/service-proof" }
window.readModel = () => editor.getModels().map((model) => model.getValue())
window.visibleEditorValues = () => editor.getEditors()
  .filter(view => view.getDomNode()?.isConnected && view.getDomNode().getClientRects().length)
  .map(view => view.getValue())
const compact = innerWidth < 960
// Match Main.vue's direct children so the original #container > .main-right-panel
// styles apply. Leave the sidebar empty to isolate the module under test.
const app = createApp({
  render: () => [
    h(Symbols),
    h(ElContainer, { id: "container", class: "overflow-hidden h-screen" }, () => [
      h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" }),
      h(ServicePage),
    ]),
  ],
})
app.use(ElementPlus)
app.component("YbIcon", Icon)
app.mount("#app")
