import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/components/YbBaseDialog/index.vue?vue&type=style&index=0&lang.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import Setup from "./src/render/components/Setup/Index.vue"
import Onboarding from "./src/render/components/ModuleOnboarding/index.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import { AppModules, AppStore } from "./settings-adapters.mjs"

const query = new URLSearchParams(location.search)
const mode = query.get("mode"), theme = query.get("theme")
document.documentElement.className = theme
document.documentElement.lang = theme === "dark" ? "zh" : "en"
window.Server = { isMacOS: true, isWindows: false, isLinux: false }
const supported = AppModules.filter(module => !module.platform || module.platform.includes("macOS")).map(module => module.typeFlag)
const app = createApp({
  render() {
    return h("div", { id: "container", style: { height: "100vh", display: "flex" } }, [
      h(Symbols),
      mode !== "onboarding" && h("div", { style: { width: innerWidth >= 960 ? "280px" : "45px", flexShrink: 0 } }),
      mode === "onboarding"
        ? h(Onboarding, { supportedFlags: supported, onResolved: destination => { window.captureDestination = destination } })
        : h(Setup),
    ])
  },
})
app.use(ElementPlus)
app.component("YbIcon", Icon)
app.mount("#app")
const box = el => {
  const r = el.getBoundingClientRect()
  return { x: Math.round(r.x), y: Math.round(r.y), width: Math.floor(r.width), height: Math.floor(r.height) }
}
window.inspectSettings = () => {
  const onboarding = mode === "onboarding"
  const panel = document.querySelector(onboarding ? ".el-dialog" : ".soft-index-panel")
  const list = sel => Array.from(panel.querySelectorAll(sel))
  const cards = list(onboarding ? "button[aria-pressed]" : ".grid > div")
  const grid = cards[0]?.parentElement
  return { viewport: [innerWidth, innerHeight], scale: devicePixelRatio, box: box(panel),
    total: supported.length, title: panel.querySelector("h2")?.textContent,
    tabs: list("button[role=tab]").map(b => b.innerText), groups: list(".module-type").map(g => g.innerText.trim()),
    body: onboarding ? box(panel.querySelector(".el-dialog__body")) : null,
    footerBox: onboarding ? box(panel.querySelector(".el-dialog__footer")) : null,
    count: panel.querySelector("[role=status]")?.textContent.trim(),
    grid: grid && getComputedStyle(grid).gridTemplateColumns, gap: grid && getComputedStyle(grid).gap,
    firstCard: cards.length ? box(cards[0]) : null, cards: cards.length,
    selectedPresets: cards.filter(b => b.getAttribute("aria-pressed") === "true").map(b => b.querySelector("strong").innerText),
    footer: list(".el-dialog__footer button").map(b => b.innerText.trim()),
    texts: list(".el-dialog__body .text-sm").map(el => el.innerText.trim()),
    firstItems: cards.slice(0, 8).map(c => c.innerText.trim()), checked: { ...AppStore().config.setup.common.showItem } }
}
