import { createApp, h } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "element-plus/theme-chalk/dark/css-vars.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/dark.scss"
import "./src/render/style/light.scss"
import Table from "./src/render/components/VersionManager/static/index.vue"
import { ElCard } from "element-plus"
import { editor } from "monaco-editor/esm/vs/editor/editor.api.js"
import rows from "./static-rows.json"
import Logs from "./src/render/components/Nginx/Logs.vue"
import Config from "./src/render/components/Nginx/Config.vue"
import RedisConfig from "./src/render/components/Redis/Config.vue"
import RedisLogs from "./src/render/components/Redis/Logs.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
const mode = new URLSearchParams(location.search).get("mode") || "config"
const dark = new URLSearchParams(location.search).get("theme") === "dark"
document.documentElement.className = dark ? "dark" : "light"
document.documentElement.lang = dark ? "zh" : "en"
window.Server = { isWindows: false, NginxDir: "/visual-fixture", RedisDir: "/redis-fixture" }
window.readModel = () => editor.getModels().map((m) => m.getValue())
window.inspectPane = () => {
  const panel = document.querySelector(".module-config, .version-manager")
  const grid = panel.querySelector(".grid")
  const box = panel.getBoundingClientRect()
  const children = (selector) => Array.from(panel.querySelectorAll(selector))
  const footer = children(".el-card__footer button")
  const tokens = children(".view-line:first-child > span > span").slice(0, 18)
  const row = panel.querySelector(".el-table-v2__row")
  return {
    viewport: [innerWidth, innerHeight],
    scale: devicePixelRatio,
    box: {
      x: Math.round(box.x),
      y: Math.round(box.y),
      width: Math.floor(box.width),
      height: Math.floor(box.height),
    },
    columns: grid ? getComputedStyle(grid).gridTemplateColumns : null,
    values: children(".el-input input").map((input) => input.value),
    checked: children(".el-checkbox__original").map((input) => input.checked),
    gzip: panel.querySelector(".el-select__selected-item:not(.is-hidden)")?.textContent,
    footer: footer.length,
    disabled: footer.map((button) => button.disabled),
    lines: panel.querySelector(".view-lines")?.textContent.slice(0, 110),
    readOnly: editor.getEditors()[0]?.getRawOptions().readOnly,
    lineNumbers: children(".line-numbers").length,
    minimap: !!panel.querySelector(".minimap canvas"),
    visualLines: children(".view-line").length,
    font: tokens[0] ? getComputedStyle(tokens[0]).fontFamily : undefined,
    fontSize: tokens[0] ? getComputedStyle(tokens[0]).fontSize : undefined,
    lineHeight: tokens[0] ? getComputedStyle(tokens[0]).lineHeight : undefined,
    firstLineColors: tokens.map((token) => [token.textContent, getComputedStyle(token).color]),
    rowHeight: row?.getBoundingClientRect().height,
    staticRows: children(".el-table-v2__row").length,
    installed: children(".installed").length,
    headers: children(".el-table-v2__header-cell").map((cell) => cell.innerText.trim()),
  }
}
const inset = () => (innerWidth >= 960 ? 280 : 45)
const root = createApp({
  render: () =>
    h("div", { id: "container", style: { height: "100vh", display: "flex" } }, [
      h(Symbols),
      h(
        "div",
        {
          class: "soft-index-panel main-right-panel",
          style: {
            marginLeft: inset() + "px",
            width: "calc(100% - " + inset() + "px)",
            height: "100%",
            padding: "60px 14px 0",
            display: "flex",
            flexDirection: "column",
          },
        },
        [
          h("div", { class: "main-block" }, [
            mode === "config"
              ? h(Config)
              : mode === "redis-config" ? h(RedisConfig)
              : mode === "redis-log" ? h(RedisLogs)
              : mode === "static"
                ? h(ElCard, { class: "version-manager" }, () =>
                    h(Table, { typeFlag: "nginx", items: rows }),
                  )
                : h(Logs, { type: mode === "error" ? "error" : "access" }),
          ]),
        ],
      ),
    ]),
})
root.use(ElementPlus)
root.component("YbIcon", Icon)
root.mount("#app")
