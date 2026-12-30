import { reactive } from "vue"
export { AppStore, I18nT } from "./settings-adapters.mjs"
export { AppAllLang } from "./src/lang/catalog.ts"
export const SetupStore = () => reactive({tab:"base"})
export const reactiveBind = reactive, uuid = () => "proof"
export const FlyEnvHelperSetup = { loading:false }
export const AppToolStore = reactive({floatShow:false})
export const AISetup = {init(){}, initCompositionEvent(){}, deinitCompositionEvent(){}}
export const AIStore = () => ({chatList:[]})
const brew = reactive({brewRunning:false, brewSrc:""})
export const BrewStore = () => brew
export const RendererLanguage = {switchLocale: async locale => locale}
export const lang = {listCustom: async () => []}
// Same selected mirror as the macOS comparison host. No user configuration
// is loaded, and none of the original privileged operations are reachable.
const sources = "/opt/local/etc/macports/sources.conf"
const mirror = "rsync://pek.cn.rsync.macports.org/macports/release/tarballs/ports.tar"
const snapshot = "/capture-cache/macports-source-proof"
const preview = [
  {path:sources, content:[
    "# MacPorts system-wide configuration file for ports tree sources.", "#",
    "# To change how MacPorts fetches base, see rsync_server and rsync_dir in",
    "# macports.conf.", "", '# To add a local source, add a "file://" entry.', "#", mirror + " [default]",
  ].join("\n")},
  {path:"/opt/local/etc/macports/macports.conf", content:[
    "# MacPorts system-wide configuration file.",
    "# Commented-out values are defaults unless otherwise noted.", "",
    "# Directory under which MacPorts should install ports. This must be",
    "# where MacPorts itself is installed.", "prefix              /opt/local", "",
    "rsync_server pek.cn.rsync.macports.org",
  ].join("\n")},
]
export const fs = {
  existsSync: async file => file === sources,
  readFile: async file => {
    if (file !== sources) throw Error(file)
    return mirror + " [default]\n"
  },
  mkdirp: async path => {
    if (path !== snapshot) throw Error(path)
  },
  writeFile: async (path, content) => {
    if (!preview.some(file => path === snapshot + "/" + file.path.split("/").at(-1) && file.content === content))
      throw Error(path)
  },
}
export const shell = {}
export const clipboard = {writeText: text => window.copied = text}
export const MessageSuccess = message => window.message = message
export const MessageError = message => { throw Error(message) }
export const app = { getLoginItemSettings: async () => ({openAtLogin:false}) }
export const nativeTheme = {shouldUseDarkColors: async () => document.documentElement.className === "dark"}
export default class Boundary {
  static isInstalling() { return false }
  static send(route, action, source) {
    if (route === "app-fork:brew" && action === "currentSrc")
      return {then(fn) { fn("brew", {code:0,data:"default"}) }}
    if (route === "app-fork:macports" && action === "changSrc" && source.url === mirror)
      return {then(fn) { fn("macports", {code:0,data:{files:preview}}) }}
    throw Error(route)
  }
  static off() {}
}
