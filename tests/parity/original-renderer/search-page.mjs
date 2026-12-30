import { getCurrentInstance, h } from "vue"
import Sidebar from "./src/render/components/Aside/Index.vue"
import { createPinia } from "pinia"
import PoperFix from "./src/render/core/directive/PoperFix"
import { AppStore, I18nT } from "./bun-deno-adapters.mjs"
import profile, { base } from "@proof/service-profiles"

const pages = import.meta.glob("./src/render/components/{Elasticsearch,MeiliSearch,OpenSearch,Typesense,ZincSearch}/{Index,aside}.vue",
  { eager: true, import: "default" })
const page = name => pages["./src/render/components/" + profile.folder + "/" + name + ".vue"]
const query = new URLSearchParams(location.search)
const locale = query.get("lang")
// Render the original Aside template, including the four top actions and
// fixed footer. Its application-wide stores and actions remain isolated.
export const SelectedAside = Sidebar
export function sidebarModel(compact) {
  document.documentElement.lang = locale
  const unavailable = () => { throw Error("Outside search sidebar fixture") }
  return {
    I18nT, appStore: { asideExpanded: !compact && !query.has("fold") },
    topToolStyle: null, groupClass: "", groupTooltip: I18nT("common.startupGroup.controlLegacyTooltip"),
    currentPage: "/" + profile.module,
    allModule: [{ label: locale === "zh" ? "搜索引擎" : "Search Engine", sub: [profile.module] }],
    isCustomerModule: () => false, getAsideComponent: () => page("aside"),
    appExit: unavailable, showLog: unavailable, groupDo: unavailable, asideExpandChange: unavailable, nav: unavailable,
  }
}
export default {
  setup() {
    document.documentElement.lang = locale
    document.documentElement.className = query.get("theme")
    window.Server.BaseDir = base + "/server"
    window.Server.BrewCellar = "/visual/Cellar"
    const app = AppStore()
    app.config.setup.theme = query.get("theme")
    app.editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(createPinia()).use(PoperFix)
    return () => h(page("Index"))
  },
}
