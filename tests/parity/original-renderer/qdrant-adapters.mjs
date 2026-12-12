// Load Qdrant/Index.vue with the original ServiceManager, Conf, Log and Static UI.
import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import { editor } from "monaco-editor/esm/vs/editor/editor.api.js"
import profiles from "@proof/service-profiles"
import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"
import { AppStore as appStore, BrewStore as serviceStore } from "./service-adapters.mjs"
import { fs as readOnly } from "./fixture-adapters.mjs"
export { AppModuleSetup, I18nT } from "./service-adapters.mjs"
export { FileWatcher, dialog, nativeTheme } from "./fixture-adapters.mjs"

window.qdrantEditor = () => editor.getEditors()
  .filter(view => view.getDomNode()?.isConnected && view.getDomNode().getClientRects().length)
  .map(view => ({
    readOnly: view.getRawOptions().readOnly,
    language: view.getModel().getLanguageId(),
  }))
window.readFiles = []
export const fs = {
  ...readOnly,
  async readFile(file) {
    const value = await readOnly.readFile(file)
    window.readFiles.push(file)
    return value
  },
}
export const clipboard = { writeText: text => { window.copied = text } }
export const shell = { async openExternal(url) { window.link = url } }
export const AppStore = () => ({ ...appStore(), envIndex: 1 })

// Exact mac/arm release list from the qdrant catalog. External installations
// do not imply a Static installation of the same version.
const versions = ["1.20.3", "1.19.2", "1.18.3", "1.17.1", "1.16.3", "1.15.5", "1.14.1",
  "1.13.6", "1.12.6", "1.11.5", "1.10.1", "1.9.7", "1.8.4", "1.7.4", "1.6.1", "1.5.1",
  "1.4.1", "1.3.2", "1.2.2"]
const releases = versions.map(version => {
  const appDir = profiles.baseDir + "/qdrant/" + version
  return new ModuleStaticItem({ typeFlag: "qdrant", version, name: "Qdrant-" + version,
    url: "https://github.com/qdrant/qdrant/releases/download/v" + version + "/qdrant-aarch64-apple-darwin.tar.gz",
    appDir, bin: appDir + "/qdrant", installed: profiles.staticInstalled.includes(version) })
})
const service = serviceStore()
const state = reactive({
  ...service.module("qdrant"),
  static: [...releases], staticFetching: false,
  fetchStatic() { this.static = [...releases] },
  async fetchInstalled() { return this.installed },
})
const store = { ...service, LibUse: reactive({}), module: () => state }
export const BrewStore = () => store
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false }
export const installedVersionNote = () => ""
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus)

// Replay a managed Static row separately from the two external service directories.
const target = releases.find(row => row.version === "1.18.3")
window.markInstalled = () => { state.static.find(row => row.bin === target.bin).installed = true }
export default {
  async inspect(row) {
    if (row.bin !== target.bin || row.path !== target.appDir || state.installed.some(item => item.bin === row.bin))
      throw Error("Unexpected Qdrant target")
    return { path: row.path }
  },
  isDeleting: () => false,
  remove() { throw Error("Read-only Qdrant capture") },
}
