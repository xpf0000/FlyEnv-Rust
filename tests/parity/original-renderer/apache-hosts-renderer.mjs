import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/light.scss"
import Host from "./src/render/components/Host/Index.vue"
import Edit from "./src/render/components/Host/Edit.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import { rows } from "./apache-hosts-adapters.mjs"

document.documentElement.lang = "en"
document.documentElement.className = "light"
window.Server = { isMacOS: true, isWindows: false, BaseDir: "/private-fixture" }
const mode = new URLSearchParams(location.search).get("edit")
const editing = mode === "1"
const app = createApp({
  render: () => h("div", { id: "container", style: { display: "flex", height: "100vh" } }, [
    h(Symbols),
    h("div", { style: { marginLeft: "280px", width: "calc(100% - 280px)", height: "100%", padding: "18px 14px 0", display:"flex", flexDirection:"column" } },
      [h(Host), mode ? h(Edit, { isEdit: editing, edit: editing ? rows.find(row => row.name === "first.test") : {} }) : null]),
  ]),
})
app.use(ElementPlus)
app.component("YbIcon", Icon)
app.mount("#app")
