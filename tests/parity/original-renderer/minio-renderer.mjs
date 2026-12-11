import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/light.scss"
import Page from "./src/render/components/Minio/Index.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"

document.documentElement.className = "light"
document.documentElement.lang = "en"
window.Server = {isWindows: false, isMacOS: true, BaseDir: "/visual-fixture"}
const app = createApp({render: () => h("div", {id: "container", style: {display: "flex", height: "100vh"}}, [
  h(Symbols),
  h("div", {style: {marginLeft: "280px", width: "calc(100% - 280px)", height: "100%", padding: "18px 14px 0",
    display: "flex", flexDirection: "column"}}, [h(Page)]),
])})
app.use(ElementPlus)
app.component("YbIcon", Icon)
app.mount("#app")
