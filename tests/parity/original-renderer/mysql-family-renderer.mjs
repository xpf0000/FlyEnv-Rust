import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import { editor } from "monaco-editor/esm/vs/editor/editor.api.js"
import { overlays } from "./mysql-family-adapters.mjs"
import MySQL from "./src/render/components/Mysql/Index.vue"
import MariaDB from "./src/render/components/MariaDB/Index.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import profiles from "./mysql-family-profiles.json"

document.documentElement.className = "light"
document.documentElement.lang = "en"
const family = new URLSearchParams(location.search).get("family")
window.Server = { isWindows: false, isMacOS: true, MysqlDir: profiles.mysql.base, MariaDBDir: profiles.mariadb.base }
window.readModel = () => editor.getModels().map((model) => model.getValue())
window.showLogMatch = query => {
  const view = editor.getEditors().find(item => item.getModel())
  const match = view?.getModel()?.findMatches(query, false, false, false, null, false, 1)[0]
  if (!match) return false
  view.setSelection(match.range)
  view.revealRangeInCenterIfOutsideViewport(match.range)
  return true
}
const inset = innerWidth < 960 ? 45 : 280
const app = createApp({
  render: () =>
    h("div", { id: "container", style: { display: "flex", height: "100vh" } }, [
      h(Symbols),
      ...overlays.value,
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
        [h(family === "mysql" ? MySQL : MariaDB)],
      ),
    ]),
})
app.use(ElementPlus)
app.component("YbIcon", Icon)
app.mount("#app")
