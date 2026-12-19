import { createApp, h, nextTick } from "vue"
import ElementPlus, { ElConfigProvider, ElContainer } from "element-plus"
import { applyLanguagePayload, AppI18n } from "./src/lang/runtime"
import { loadElementPlusLocale } from "./src/lang/render"
import 'element-plus/dist/index.css'
import 'element-plus/theme-chalk/dark/css-vars.css'
import './src/render/index.scss'
import './src/render/style/index.scss'
import './src/render/style/light.scss'
import './src/render/style/dark.scss'
import Tools from './src/render/components/Tools/Index.vue'
import Icon from './src/render/components/VueSvgIcon/use.vue'
import Symbols from './src/render/components/VueSvgIcon/svg.vue'
import { AppToolStore } from './src/render/components/Tools/store.ts'

const query = new URLSearchParams(location.search)
const lang = query.get("lang") ?? "en"
document.documentElement.lang = lang
document.documentElement.className = query.get("theme") ?? "light"
window.Server = { isMacOS: true, isWindows: false, isLinux: false, BaseDir: "/reference-tools" }
const dictionaries = import.meta.glob("./src/lang/{en,zh,vi}/{base,common,tools,toolType,util}.json", { eager: true, import: "default" })
function messages(locale) {
  return Object.fromEntries(Object.entries(dictionaries).filter(([name]) => name.includes("/" + locale + "/"))
    .map(([name, value]) => [name.split("/").at(-1).replace(".json", ""), value]))
}
applyLanguagePayload({ locale: lang, messages: messages(lang), fallbackLocale: "en", fallbackMessages: messages("en") })
const elementLocale = await loadElementPlusLocale(lang)
const width = Number(query.get("width"))
const sidebarWidth = width === 800 ? 45 : 280
const app = createApp({ render: () => h(ElConfigProvider, { locale: elementLocale }, () => [
  h(Symbols),
  h(ElContainer, { id: "container", class: "overflow-hidden h-screen" }, () => [
    // Retain Main.vue's production ancestor and the known global sidebar width.
    // The global sidebar's service controls are outside this fixture.
    h("div", { class: "aside shrink-0", style: { width: sidebarWidth + "px" } }),
    h(Tools),
  ]),
]) })
app.use(AppI18n()).use(ElementPlus).component("YbIcon", Icon)
app.mount("#app")
await nextTick()
AppToolStore.expand = query.get("folded") !== "1"
AppToolStore.id = query.get("tool")
window.referenceToolsStore = AppToolStore
