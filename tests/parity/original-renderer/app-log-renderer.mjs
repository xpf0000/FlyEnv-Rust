import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import { editor } from "monaco-editor/esm/vs/editor/editor.api.js"
import Journal from "./src/render/components/AppLog/log.vue"
import { AppLogStore } from "./src/render/components/AppLog/store"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
document.documentElement.className = new URLSearchParams(location.search).get("theme") || "light"
document.documentElement.lang = "en"
window.Server = { BaseDir: "/journal-fixture", isWindows: false }
window.readJournal = () => editor.getModels()[0]?.getValue()
AppLogStore.init().then(() => {
  const app = createApp({ render: () => h("div", [h(Symbols), h(Journal)]) })
  app.use(ElementPlus)
  app.component("YbIcon", Icon)
  app.mount("#app")
})
