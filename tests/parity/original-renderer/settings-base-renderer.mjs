import { createApp, h } from "vue"
import ElementPlus, {ElConfigProvider, ElContainer} from "element-plus"
import zh from "element-plus/es/locale/lang/zh-cn"
import en from "element-plus/es/locale/lang/en"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import Setup from "./src/render/components/Setup/Index.vue"
import Aside from "./src/render/components/Aside/Index.vue"
import Floating from "./src/render/components/FloatBtn/index.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import {AppStore,I18nT} from "./settings-base-adapters.mjs"
const query = new URLSearchParams(location.search)
const theme = query.get("theme"), lang = query.get("lang")
document.documentElement.className = theme
document.documentElement.lang = lang
window.Server = {isMacOS:true,BrewCellar:true,MacPorts:true,Cache:"/capture-cache"}
const store = AppStore()
store.asideExpanded = innerWidth >= 960
store.currentPage = "/"
store.floatBtnShow = true
Object.assign(store.config.setup,{lang,theme,autoCheck:true,proxy:{on:false,fastProxy:"",proxy:""}})
const app = createApp({render: () => [
  h(Symbols),
  h(ElConfigProvider, {locale:lang === "zh" ? zh : en}, () =>
    h(ElContainer,{id:"container",class:"overflow-hidden h-screen"}, () => [
      h(Aside), store.currentPage === "/setup" && h(Setup)
    ])),
  h(Floating),
]}).component("yb-icon", Icon).use(ElementPlus)
app.config.globalProperties.$t = I18nT
app.mount("#app")
window.inspectBase = () => {
  const result = {}
  for (const selector of [
    ".setup-menu li", ".setup-menu svg", "[role=tablist]", ".setup-common", ".row-2", ".plant-title",
    ".plant-title button", ".main", ".el-form-item__label", ".el-input__wrapper", ".el-input-group__append",
    ".el-input-group__append button", ".el-select__wrapper", ".brew-src button", ".el-switch__core",
    ".el-radio-button__inner", ".setup-common > .row-2:last-child .main > button", ".app-ai-btn",
  ]) {
    result[selector] = [...document.querySelectorAll(selector)].map(el => {
      const {x,y,width,height} = el.getBoundingClientRect()
      const css = getComputedStyle(el)
      return [x,y,width,height,el.innerText?.trim(),css.backgroundColor,css.color,css.fontSize]
    })
  }
  return result
}
