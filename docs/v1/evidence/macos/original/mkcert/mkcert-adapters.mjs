import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"
import profile from "@proof/service-profiles"
import { AppStore as baseStore, Setup as serviceSetup, ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
export { AppModuleSetup, ServiceActionStore } from "./service-adapters.mjs"
export { nativeTheme, FileWatcher } from "./fixture-adapters.mjs"

const dictionaries = import.meta.glob("./src/lang/{en,zh}/{mkcert,host,versionmanager,setup}.json", {
  eager: true, import: "default",
})
export function I18nT(key, args = {}) {
  const [group, ...parts] = key.split(".")
  const name = "./src/lang/" + document.documentElement.lang + "/" + group + ".json"
  const value = parts.reduce((value, part) => value?.[part], dictionaries[name]) ?? translate(key)
  return typeof value === "string" ? value.replace(/\{(\w+)\}/g, (m, k) => args[k] ?? m) : value
}

function unavailable() { throw Error("Outside the offscreen MkCert probe") }

export const AppStore = () => app
const app = reactive({ ...baseStore(), versionInitiated: true, hosts: [], currentPage: "/mkcert", envIndex: 1 })
app.config.setup.alias = {}
app.config.setup.common = { showItem: {} }
export const SetupStore = () => ({ isActive: false })
export const ProjectItem = {}
export const Project = {}
export const clipboard = { writeText(text) { window.copied = text } }
export const shell = {
  openPath(file) { window.revealed = file },
  async openExternal(url) { window.link = url },
  async showItemInFolder(path) { window.revealed = path },
}
export const MessageError = message => { window.probeError = message }
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus).use(PoperFix).component("YbIcon", Icon)

ServiceActionStore.appPath = [profile.rows[0].path]
ServiceActionStore.fetchPath = () => {}
ServiceActionStore.isInAppEnv = row => row.bin === profile.rows[0].bin
export const Setup = flag => ({
  ...serviceSetup(flag), appStore: app,
  isInAppEnv: row => ServiceActionStore.isInAppEnv(row),
  fetchData() { window.requestedVersions = flag },
  getNote: row => row.note ?? "",
})

const releases = profile.static.map(entry => new ModuleStaticItem(entry))
const state = reactive({
  brew: profile.brew, brewFetching: false, async fetchBrew() { return true },
  installed: profile.rows, isService: false,
  static: [...releases], staticFetching: false, sdkman: [],
  fetchStatic() { this.static = [...releases] },
  async fetchInstalled() { return this.installed },
})
const versions = { LibUse: reactive({}), module: () => state, currentVersion: () => undefined }
export const BrewStore = () => { window.Server.BrewCellar = "/visual/Cellar"; return versions }
export const BrewSetup = {}
export const MacPortsSetup = {}
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = unavailable
export const installedVersionNote = () => ""
export const dialog = { showOpenDialog: unavailable }
export const fs = {}
const mkcert = reactive({
  push: unavailable, send: unavailable, inspect: unavailable, remove: unavailable,
  caroot: "", bulkResults: [], installing: false, installEnd: false, canCancel: false,
  fetchCARoot() { this.caroot = "/private/tmp/flyenv-mkcert/authority" },
  attach() {}, onUnmounted() {},
  installCA: unavailable,
  generateCerts(hosts, _dom, bin) {
    window.recorded = { ids: hosts.map(h => h.id), bin }
    this.installing = true
    this.canCancel = true
  },
  taskConfirm() {
    this.installing = false
    this.bulkResults = [{id: 1, ok: true}, {id: 2, ok: false, error: "Certificate and private key do not match"}]
  },
})
window.populate = () => { app.hosts = profile.hosts }
window.finish = () => { mkcert.installEnd = true; mkcert.canCancel = false }
window.noVersions = () => { state.installed = []; mkcert.caroot = "" }
export default mkcert
