import { reactive } from "vue"
import fixture from "./host-rows.json"
import editorConfig from "./src/render/store/module/EditorConfig"
const query = new URLSearchParams(location.search)
export const rows = query.has("empty") ? [] : fixture.drawer || query.has("edit") ? fixture.before : fixture.saved
const lang = new URLSearchParams(location.search).get("lang") === "zh" ? "zh" : "en"
const dictionaries = import.meta.glob("./src/lang/{en,zh}/{base,host,common,cron,conf}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...segments] = key.split(".")
  return segments.reduce((dict, part) => dict?.[part], dictionaries["./src/lang/" + lang + "/" + group + ".json"]) ?? key
}
const store = reactive({ currentPage: "/hosts", hosts: rows, initHost: async () => rows, config: { setup: { common: { showItem: { apache: true, nginx: true } }, hosts: { write: query.has("enabled") || !!fixture.writeHosts } } } })
export const AppStore = () => store
store.editorConfig = editorConfig
export const nativeTheme = { shouldUseDarkColors: async () => query.get("theme") === "dark" }
export const reloadWebServer = unavailable
export const BrewStore = () => ({ module: name => ({ installed: (fixture.engines ?? ["nginx", "apache"]).includes(name) ? [{run:true}] : name === "php" ? [{version:"8.7", num:87, run:false}] : [] }) })
export const SetupStore = () => ({ isActive: false })
export const HostStore = { tab: "php", index: 1, tabList: () => rows }
export const ensureDataDirectoryReady = async () => false
function unavailable() { throw Error("Operation outside the read-only Host capture") }
export const VueExtend = unavailable
export const handleHost = unavailable, MessageError = unavailable, MessageSuccess = unavailable
export const uuid = () => "fixture1"
export default {}

// Render the original rewrite controls and editor frame without opening files,
// starting watchers, or launching a Monaco worker in this read-only capture.
const flag = query.get("vhost")
const expected = "/private-fixture/vhost/" + flag + "/" + rows[0]?.id + ".conf"
export const fs = {
  existsSync: async path => !!flag && path === expected,
  readFile: async path => flag && path === expected ? fixture.vhosts[flag] : unavailable(),
}
export const shell = { openPath: unavailable, showItemInFolder: unavailable }
export const Project = { openPath: unavailable }
export const HostNginxRewriteSetup = {
  initNginxRewrites() {}, initNginxRewriteCustomWatch() {}, nginxRewriteDefault: {}, nginxRewriteCustom: {},
  initFileWatch: unavailable, stopFileWatch() {}
}
export const EditorConfigMake = async () => ({})
export const EditorCreate = () => undefined
export const EditorDestroy = () => {}
export const dialog = {}, clipboard = { writeText: unavailable }
