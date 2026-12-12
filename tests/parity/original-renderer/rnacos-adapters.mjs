// Keep the real service, configuration, log and version components mounted by Rnacos/Index.
import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import profiles from "@proof/service-profiles"
import versions from "./src/lang/en/versionmanager.json"
import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"
import { AppStore as appStore, BrewStore as serviceStore, I18nT as commonTranslation } from "./service-adapters.mjs"
export { AppModuleSetup } from "./service-adapters.mjs"
import { fs as readOnly } from "./fixture-adapters.mjs"
export { FileWatcher, dialog, nativeTheme } from "./fixture-adapters.mjs"

// Verify the file selected even when the captured stdout and stderr are both empty.
window.readFiles = []
export const fs = {
  ...readOnly,
  async readFile(file) {
    const value = await readOnly.readFile(file)
    window.readFiles.push(file)
    return value
  },
}

export const I18nT = key => key.startsWith("versionmanager.")
  ? versions[key.split(".")[1]] ?? key
  : commonTranslation(key)
export const clipboard = { writeText: text => { window.copied = text } }
export const shell = { async openExternal(url) { window.link = url } }
export const AppStore = () => ({ ...appStore(), envIndex: 1 })

// Frozen r-nacos/mac/arm response, independent of the external 0.8.6 service binary.
const releases = ["0.8.9", "0.7.10", "0.6.22", "0.5.23"].map(version => {
  const appDir = profiles.baseDir + "/rnacos/" + version
  return new ModuleStaticItem({ typeFlag: "rnacos", version, name: "R-Nacos-" + version,
    url: "https://github.com/nacos-group/r-nacos/releases/download/v" + version + "/rnacos-aarch64-apple-darwin-v" + version + ".tar.gz",
    appDir, bin: appDir + "/rnacos" })
})
const service = serviceStore()
const state = reactive({
  ...service.module("rnacos"),
  static: [...releases], staticFetching: false,
  brew: [{ name: "r-nacos", version: "0.8.6", installed: false }], brewFetching: false,
  fetchStatic() { this.static = [...releases] },
  async fetchInstalled() { return this.installed },
})
const store = { ...service, LibUse: reactive({}), module: () => state }
export const BrewStore = () => {
  Object.assign(window.Server, { Static: "/visual-static", Lang: "en", BrewCellar: "/visual/Cellar" })
  return store
}
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus)
export const installedVersionNote = () => ""

// Only replay a managed 0.8.9 inspection. No install, remove or terminal action is available.
const target = releases[0]
window.markInstalled = () => { state.static.find(row => row.bin === target.bin).installed = true }
export default {
  async inspect(row) {
    if (row.bin !== target.bin || row.path !== target.appDir) throw Error("Unexpected R-Nacos target")
    return { path: row.path }
  },
  isDeleting: () => false,
  remove() { throw Error("Read-only R-Nacos capture") },
}
