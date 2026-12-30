import { createApp, h } from "vue"
import ElementPlus, { ElAside, ElScrollbar } from "element-plus"
import zhCN from "element-plus/es/locale/lang/zh-cn.mjs"
import en from "element-plus/es/locale/lang/en.mjs"
import "element-plus/dist/index.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import Host from "./src/render/components/Host/Index.vue"
import HostAside from "./src/render/components/Host/aside.vue"
import Link from "./src/render/components/Host/Link.vue"
import Edit from "./src/render/components/Host/Edit.vue"
import TomcatEdit from "./src/render/components/Host/Tomcat/Edit.vue"
import Vhost from "./src/render/components/Host/Vhost.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import { rows, I18nT } from "./apache-hosts-adapters.mjs"

const query = new URLSearchParams(location.search)
document.documentElement.lang = query.get("lang") || "en"
document.documentElement.className = query.get("theme") || "light"
const sidebar = query.has("narrow") ? "45px" : "280px"
window.Server = { isMacOS: true, isWindows: false, BaseDir: "/private-fixture" }
const mode = new URLSearchParams(location.search).get("edit")
const editing = mode === "1"
// Recreate the surrounding Aside/Index.vue group with a single visible
// project. Host/aside.vue and its SVG, label and active state are unmodified.
const aside = () => h(ElAside, { width: sidebar, class: query.has("narrow") ? "aside fold" : "aside expanded", style: {position: "absolute"} }, () =>
  h("div", {class: "aside-inner"}, [
    h("ul", {class: "top-tool mt-3 pt-2"}, [h("li")]),
    h(ElScrollbar, {}, () => h("ul", {class: "menu top-menu"}, [
      h("div", {style: "margin-top:15px", class: "module-type flex items-center gap-3 pb-3 pl-1 text-sm mb-3 mt-5 text-zinc-600 dark:text-gray-300"}, [
        h("span", {class: "shrink-0"}, I18nT("common.label.site")),
        h("span", {"aria-hidden": true, class: "h-px flex-1 bg-[var(--flyenv-sidebar-divider-color)]"}),
      ]),
      h(HostAside),
    ])),
  ]))
const app = createApp({
  render: () => h("div", { id: "container", style: { display: "flex", height: "100vh" } }, [
    h(Symbols),
    query.has("aside") ? aside() : null,
    h("div", { style: { marginLeft: sidebar, width: "calc(100% - " + sidebar + ")", height: "100%", padding: "18px 14px 0", display:"flex", flexDirection:"column" } },
      [h(Host), query.has("tomcatHelper") ? h(TomcatEdit, { isEdit: false, edit: {} }) : mode ? h(Edit, { isEdit: editing, edit: editing ? rows.find(row => row.name === "first.test") : {} }) : null,
        query.has("vhost") ? h(Vhost, { item: {flag: query.get("vhost"), item: rows[0]} }) : null,
        query.has("links") ? h(Link, { host: rows.find(row => row.name === "renamed.test") }) : null]),
  ]),
})
app.config.globalProperties.$t = I18nT
app.use(ElementPlus, {locale: query.get("lang") === "zh" ? zhCN : en})
app.component("YbIcon", Icon)
app.mount("#app")
