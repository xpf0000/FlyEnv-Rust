import { createApp, h } from "vue"
import ElementPlus, { ElAside, ElConfigProvider, ElContainer, ElScrollbar } from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import { editor } from "monaco-editor/esm/vs/editor/editor.api.js"
import ServicePage from "@proof/service-page"
import GitAside from "./src/render/components/Git/aside.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"

document.documentElement.className = "light"
document.documentElement.lang = "en"
const query = new URLSearchParams(location.search)
window.Server = { isWindows: false, isMacOS: true, ApacheDir: "/apache-proof", BaseDir: query.get("baseDir") || "/service-proof" }
window.readModel = () => editor.getModels().map((model) => model.getValue())
window.visibleEditorValues = () => editor.getEditors()
  .filter(view => view.getDomNode()?.isConnected && view.getDomNode().getClientRects().length)
  .map(view => view.getValue())
const compact = innerWidth < 960
// Match Main.vue's direct children so the original #container > .main-right-panel
// styles apply. Leave the sidebar empty to isolate the module under test.
const container = () => h(ElContainer, { id: "container", class: "overflow-hidden h-screen" }, () => [
  h(ElAside, { width: "280px", class: compact ? "aside fold" : "aside expanded" }, () =>
    h("div", { class: "aside-inner" }, [
      h("ul", {class:"top-tool mt-3 pt-2"}, [h("li")]),
      h(ElScrollbar, {}, () => h("ul", {class:"menu top-menu"}, [
        h("div", {style:"margin-top:15px",class:"module-type flex items-center gap-3 pb-3 pl-1 text-sm mb-3 mt-5 text-zinc-600 dark:text-gray-300"}, [
          h("span", {class:"shrink-0"}, query.get("lang")==="zh" ? "其他" : "Other"),
          h("span", {"aria-hidden":true,class:"h-px flex-1 bg-[var(--flyenv-sidebar-divider-color)]"}),
        ]),
        h(GitAside),
      ])),
    ])),
  h(ServicePage),
])

function mount(locale) {
  const app = createApp({
    render: () => [
      h(Symbols),
      locale ? h(ElConfigProvider, { locale }, container) : container(),
    ],
  })
  app.use(ElementPlus)
  app.component("YbIcon", Icon)
  app.mount("#app")
}

// Opt in for fixtures that reproduce Main.vue's Element Plus locale.
if (query.get("elementPlusLocale") === "flyenv") {
  import("./src/lang/render")
    .then(({ loadElementPlusLocale }) => loadElementPlusLocale(query.get("lang") ?? "en"))
    .then(mount)
} else {
  mount()
}
