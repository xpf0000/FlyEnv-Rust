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
  brew: [{ name: "httpd", version: "2.4.72", installed: true }], brewFetching: false,
  port: [{ name: "apache2", version: "2.4.63", installed: false }], portFetching: false,
})
const store = { ...service(), LibUse: reactive({}), module: () => state }
export const BrewStore = () => store
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: { apache: { rows: {
  "homebrew/core/httpd": { installedVersions: ["2.4.66"], outdated: true, eligible: true },
} } }, async loadCatalog() {} }
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus)
export const installedVersionNote = () => ""
export default { isDeleting: () => false }
