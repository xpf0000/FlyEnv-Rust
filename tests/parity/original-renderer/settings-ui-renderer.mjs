import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import Setup from "./src/render/components/Setup/Index.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { AppUI } from "./src/render/util/UI"
import Font from "./src/render/util/Font"
import { AppStore, I18nT, saved } from "./settings-ui-adapters.mjs"

const theme = new URLSearchParams(location.search).get("theme")
document.documentElement.className = theme
document.documentElement.lang = theme === "dark" ? "zh" : "en"
window.Server = { isMacOS: true, isWindows: false, isLinux: false }
// Repeat a family and change the order, without inspecting the user's font list.
window.queryLocalFonts = async () => ["Monaco", "Arial", "Menlo", "Arial"].map(family => ({ family }))
const app = createApp({
  setup() {
    AppStore().config.setup.lang = document.documentElement.lang
    AppUI()
    return () => h("div", { id: "container", style: { height: "100vh", display: "flex" } }, [
      h("div", { style: { width: innerWidth >= 960 ? "280px" : "45px", flexShrink: 0 } }),
      h(Symbols), h(Setup),
    ])
  },
})
app.use(ElementPlus)
app.config.globalProperties.$t = I18nT
app.component("YbIcon", Icon)
app.mount("#app")

window.inspectUI = () => {
  const one = selector => document.querySelector(selector)
  const all = selector => [...document.querySelectorAll(selector)]
  const box = element => {
    const { x, y, width, height } = element.getBoundingClientRect()
    return { x: Math.round(x), y: Math.round(y), width: Math.round(width), height: Math.round(height) }
  }
  const editor = one(".monaco-editor")
  const lines = one(".monaco-editor .view-lines")
  const style = getComputedStyle(lines)
  return {
    viewport: [innerWidth, innerHeight], scale: devicePixelRatio,
    panel: box(one(".soft-index-panel")),
    tabs: all("[role=tab]").map(el => el.innerText),
    families: [...Font.familys], saved: saved.at(-1), writes: saved.length,
    labels: all(".plant-title").map(el => el.innerText),
    uiFamily: getComputedStyle(one(".plant-title")).fontFamily,
    fonts: all(".brew-src .el-select").map(el => ({ value: el.innerText.trim(), box: box(el) })),
    themes: all(".el-radio-button").map(el => el.innerText),
    selected: one(".el-radio-button.is-active")?.innerText,
    fields: all(".editor-config input[type=number]").map(el => ({ value: el.value, box: box(el) })),
    options: all("[role=option]").filter(el => el.offsetHeight).map(el =>
      [...el.querySelectorAll("span")].map(span => span.innerText)),
    preview: { tokenFont: getComputedStyle(lines.querySelector(".view-line span span")).fontFamily, box: box(editor), theme: editor.className, font: style.fontFamily,
      size: style.fontSize, line: style.lineHeight, sample: lines.innerText.includes("ServerRoot") },
  }
}
