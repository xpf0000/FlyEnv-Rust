import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"
import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import { AppStore as base, BrewStore as service, AppModuleSetup as setup, I18nT as translate } from "./service-adapters.mjs"
import versions from "./src/lang/en/versionmanager.json"
export { fs, dialog, shell, clipboard, nativeTheme, FileWatcher } from "./fixture-adapters.mjs"

export const I18nT = key => key.startsWith("versionmanager.") ? versions[key.split(".")[1]] ?? key : translate(key)
export const AppStore = () => ({ ...base(), envIndex: 1 })
export const AppModuleSetup = () => {
  Object.assign(window.Server, { BrewCellar: "/visual/Cellar", MacPorts: "/visual/port" })
  return setup()
}
const state = reactive({
  ...service().module(),
  static: ["2.11.9", "2.10.2", "2.9.1", "2.8.4", "2.7.6"].map(version => {
    const appDir = "/visual/static-caddy-" + version
    return new ModuleStaticItem({ typeFlag: "caddy", version, name: "Caddy-" + version,
      url: "https://github.com/caddyserver/caddy/releases/download/v" + version + "/caddy_" + version + "_mac_arm64.tar.gz",
      appDir, bin: appDir + "/caddy", installed: false })
  }),
  staticFetching: false, fetchStatic() {},
  brew: [{ name: "caddy", version: "2.11.9", installed: true }], brewFetching: false,
  port: [{ name: "caddy", version: "2.10.2", installed: false }], portFetching: false,
})
const store = { ...service(), LibUse: reactive({}), module: () => state }
export const BrewStore = () => store
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: { caddy: { rows: {
  "homebrew/core/caddy": { installedVersions: ["2.8.4"], outdated: true, eligible: true },
} } }, async loadCatalog() {} }
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus)
export const installedVersionNote = () => ""
export default { isDeleting: () => false }
