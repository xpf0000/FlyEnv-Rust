import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import { AppStore as base, BrewStore as service, AppModuleSetup as setup, I18nT as translate } from "./service-adapters.mjs"
import versions from "./src/lang/en/versionmanager.json"
export { fs, dialog, shell, clipboard, nativeTheme, FileWatcher } from "./fixture-adapters.mjs"

export const I18nT = key => key.startsWith("versionmanager.") ? versions[key.split(".")[1]] ?? key : translate(key)
export const AppStore = () => ({ ...base(), envIndex: 1 })
export const AppModuleSetup = () => {
  Object.assign(window.Server, { NginxDir: "/visual-fixture", BrewCellar: "/visual/Cellar", MacPorts: "/visual/port" })
  return setup()
}
const state = reactive({
  ...service().module(),
  static: [], staticFetching: false, fetchStatic() {},
  brew: [], brewFetching: false, port: [], portFetching: false,
})
const store = { ...service(), LibUse: reactive({}), module: () => state }
export const BrewStore = () => store
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus)
export const installedVersionNote = () => ""
export default { isDeleting: () => false }
