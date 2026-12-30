import { getCurrentInstance, h } from "vue"
import { createPinia } from "pinia"
import { ElAside, ElScrollbar } from "element-plus"
import PoperFix from "./src/render/core/directive/PoperFix"
import { AppModuleTab } from "./src/render/core/Module"
import profile from "@proof/service-profiles"
import { AppStore } from "./common-adapters.mjs"
import { BrewStore } from "./bun-deno-adapters.mjs"

const pages = import.meta.glob("./src/render/components/{Bun,Deno,DotNet,Erlang,Flutter,GoLang,Gradle,Java,Nodejs,Perl,Python,RoadRunner,Ruby,Rust,SwooleCli,Zig}/{Index,aside}.vue", { eager: true, import: "default" })
const page = name => pages["./src/render/components/" + profile.folder + "/" + name + ".vue"]
const query = new URLSearchParams(location.search)
const locale = query.get("lang")
export const SelectedAside = props => h(ElAside, { width: "280px", class: props.compact ? "aside fold" : "aside expanded" }, () =>
  h("div", { class: "aside-inner" }, [
    h("ul", { class: "top-tool mt-3 pt-2" }),
    h(ElScrollbar, null, () => h("ul", { class: "menu top-menu" }, [
      h("div", { class: "module-type flex items-center gap-3 pb-3 pl-1 text-sm mb-3 mt-5 text-zinc-600 dark:text-gray-300",
        style: { marginTop: "15px" } }, [h("span", locale === "zh" ? "语言&运行时" : "Language & Runtime")]),
      h(page("aside")),
    ])),
  ]))
export default {
  setup() {
    document.documentElement.lang = locale
    document.documentElement.className = query.get("theme")
    const app = AppStore()
    app.config.setup.theme = document.documentElement.className
    app.versionInitiated = true
    app.config.setup.currentNodeTool = "default"
    getCurrentInstance().appContext.app.use(createPinia())
    const state = BrewStore().module(profile.module)
    state.fetchStatic = async () => { state.static = [...profile.static] }
    state.fetchInstalled = async () => true
    window.Server.SdkmanHome = "/private/tmp/fixture/sdkman"
    window.populate(false)
    getCurrentInstance().appContext.app.use(PoperFix)
    if (profile.module === "flutter") AppModuleTab.flutter = 1
    return () => h(page("Index"))
  },
}
