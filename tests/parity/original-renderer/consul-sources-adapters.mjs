// Replay the recorded ARM macOS release list and preloaded manager snapshots.
// Keep the original three Setup functions, row dispatch and delete dialog.
import { createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import versions from "./src/lang/en/versionmanager.json"
import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"
import { AppStore as baseStore, I18nT as commonTranslation } from "./fixture-adapters.mjs"
export { fs, dialog } from "./fixture-adapters.mjs"

export const I18nT = key => key.startsWith("versionmanager.")
  ? versions[key.split(".")[1]] ?? key
  : commonTranslation(key)
export const clipboard = { writeText: text => { window.copied = text } }
export const shell = { async openExternal(url) { window.link = url } }
export const AppStore = () => ({ ...baseStore(), envIndex: 1 })
export const AppModuleSetup = () => {
  Object.assign(window.Server, { BrewCellar: "/visual/Cellar", MacPorts: "/visual/port" })
  return { tab: ref(1), checkVersion() {} }
}

const releases = ["1.18.2", "1.19.2", "1.20.6", "1.21.5", "1.22.7", "2.0.4", "2.1.1"].map(version => {
  const appDir = "/private/tmp/flyenv-consul-static-window-visual/app/consul/packages/consul-" + version
  return new ModuleStaticItem({ typeFlag: "consul", version, name: "Consul-" + version,
    url: "https://releases.hashicorp.com/consul/" + version + "/consul_" + version + "_darwin_arm64.zip",
    appDir, bin: appDir + "/consul" })
})
const target = releases.find(row => row.version === "2.1.1")
const state = reactive({
  static: [...releases], staticFetching: false,
  brew: [{ name: "hashicorp/tap/consul", version: "2.1.1", installed: false }], brewFetching: false,
  port: [{ name: "consul", version: "1.22.7", installed: false }], portFetching: false,
  installed: [],
  fetchStatic() { this.static = [...releases] },
  async fetchInstalled() { return releases.filter(row => row.installed) },
})
const store = { LibUse: reactive({}), module: () => state, currentVersion: () => undefined }
export const BrewStore = () => store
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus)
window.markInstalled = () => { state.static.find(row => row.bin === target.bin).installed = true }
export const installedVersionNote = row => row.bin === target.bin ? "Release test" : ""
export default {
  inspect: async row => {
    if (row.bin !== target.bin) throw Error("Unexpected deletion target")
    return { path: row.path }
  },
  isDeleting: () => false,
  remove: () => { throw Error("Read-only Consul capture") },
}
