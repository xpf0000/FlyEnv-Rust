import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/light.scss"
import Projects from "./src/render/components/Nodejs/projects/index.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"

document.documentElement.className = "light"
document.documentElement.lang = "en"
window.Server = { isWindows: false, isMacOS: true }
const inset = innerWidth >= 960 ? 280 : 45
const app = createApp({
  render: () => h("div", { id: "container", style: { height: "100vh", display: "flex" } }, [
    h(Symbols),
    h("div", { class: "soft-index-panel main-right-panel", style: {
      marginLeft: inset + "px", width: "calc(100% - " + inset + "px)", height: "100%",
      padding: "60px 14px 0", display: "flex", flexDirection: "column",
    } }, [h("div", { class: "main-block" }, [h(Projects)])]),
  ]),
})
app.use(ElementPlus)
app.component("YbIcon", Icon)
app.mount("#app")
