import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import Setup from "./src/render/components/Setup/Index.vue"
import { I18nT } from "./about-adapters.mjs"

const theme = new URLSearchParams(location.search).get("theme")
document.documentElement.className = theme
document.documentElement.lang = theme === "dark" ? "zh" : "en"
window.Server = { isMacOS: true, isWindows: false, isLinux: false }
const app = createApp({
  render: () => h("div", { id: "container", style: { height: "100vh", display: "flex" } }, [
    h("div", { style: { width: innerWidth >= 960 ? "280px" : "45px", flexShrink: 0 } }),
    h(Setup),
  ]),
})
app.use(ElementPlus)
app.config.globalProperties.$t = I18nT
app.mount("#app")

window.inspectAbout = () => {
  const measure = element => {
    const r = element.getBoundingClientRect()
    return { x: Math.round(r.x), y: Math.round(r.y), width: Math.round(r.width), height: Math.round(r.height) }
  }
  const nodes = selector => [...document.querySelectorAll(selector)].map(node =>
    ({ text: node.textContent.trim(), box: measure(node) }))
  return { viewport: [innerWidth, innerHeight], header: nodes(".el-card__header span"),
    tabs: nodes("[role=tab]"), card: measure(document.querySelector(".el-card")),
    logo: measure(document.querySelector(".app-icon")), links: nodes(".about-panel a"),
    rows: nodes(".about-panel .el-col"), actions: nodes(".el-card button") }
}
