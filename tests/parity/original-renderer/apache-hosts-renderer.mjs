import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import Host from "./src/render/components/Host/Index.vue"
import Edit from "./src/render/components/Host/Edit.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import { rows, I18nT } from "./apache-hosts-adapters.mjs"

const query = new URLSearchParams(location.search)
document.documentElement.lang = query.get("lang") || "en"
document.documentElement.className = query.get("theme") || "light"
const sidebar = query.has("narrow") ? "45px" : "280px"
window.Server = { isMacOS: true, isWindows: false, BaseDir: "/private-fixture" }
const mode = new URLSearchParams(location.search).get("edit")
const editing = mode === "1"
const app = createApp({
  render: () => h("div", { id: "container", style: { display: "flex", height: "100vh" } }, [
    h(Symbols),
    h("div", { style: { marginLeft: sidebar, width: "calc(100% - " + sidebar + ")", height: "100%", padding: "18px 14px 0", display:"flex", flexDirection:"column" } },
      [h(Host), mode ? h(Edit, { isEdit: editing, edit: editing ? rows.find(row => row.name === "first.test") : {} }) : null]),
  ]),
})
app.config.globalProperties.$t = I18nT
app.use(ElementPlus)
app.component("YbIcon", Icon)
app.mount("#app")
