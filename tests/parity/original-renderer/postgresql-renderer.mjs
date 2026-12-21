import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import { editor } from "monaco-editor/esm/vs/editor/editor.api.js"
import PostgreSQL from "./src/render/components/PostgreSql/Index.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import profiles from "./postgresql-profiles.json"

const narrowExtension = profiles.extension && innerWidth === 800
document.documentElement.className = narrowExtension ? "dark" : "light"
document.documentElement.lang = narrowExtension ? "zh" : "en"
if (profiles.extension) {
  localStorage.setItem("pgvector-lasted-tag", JSON.stringify({ data: "v0.7.4", expire: Date.now() / 1000 + 60 }))
}
window.Server = { isWindows: false, isMacOS: true, PostgreSqlDir: profiles.base }
window.profileSaves = 0
window.readModel = () => editor.getModels().map((model) => model.getValue())
const compact = innerWidth < 960 || new URLSearchParams(location.search).get("compact") === "true"
const inset = compact ? 45 : 280
const app = createApp({
  render: () =>
    h("div", { id: "container", style: { display: "flex", height: "100vh" } }, [
      h(Symbols),
      h(
        "div",
        {
          style: {
            marginLeft: inset + "px",
            width: "calc(100% - " + inset + "px)",
            height: "100%",
            padding: "18px 14px 0",
            display: "flex",
            flexDirection: "column",
          },
        },
        [h(PostgreSQL)],
      ),
    ]),
})
app.use(ElementPlus)
app.component("YbIcon", Icon)
app.mount("#app")
