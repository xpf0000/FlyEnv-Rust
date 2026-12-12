// Only preloaded snapshots and in-memory action recorders. No shell, editors or package operations.
import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import profile from "@proof/service-profiles"
import { AppStore as baseStore, Setup as serviceSetup, ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
export { AppModuleSetup } from "./service-adapters.mjs"
export { dialog, fs, FileWatcher, nativeTheme } from "./fixture-adapters.mjs"

const dictionaries = import.meta.glob("./src/lang/en/{nodejs,host,versionmanager,setup}.json", {
  eager: true, import: "default",
})
export function I18nT(key) {
  const [group, ...keys] = key.split(".")
  const dict = dictionaries["./src/lang/en/" + group + ".json"]
  return keys.reduce((value, part) => value?.[part], dict) ?? translate(key)
}
export const AppStore = () => ({ ...baseStore(), envIndex: 1 })
export const SetupStore = () => ({ isActive: false })
export const clipboard = { writeText(text) { window.copied = text } }
export const shell = { async openExternal(url) { window.link = url } }
export const Project = { openPath(path, app) { window.opened = [path, app] } }
export const ProjectItem = {}
export const MessageError = message => { window.projectError = message }
const projects = reactive({ search: "", fetching: false, project: [] })
export const ProjectSetup = () => projects
window.populate = running => {
  projects.project = profile.projects.map(row => ({
    ...row, state: { isRun: running && row.isService, running: false },
  }))
}
ServiceActionStore.fetchPath = () => { ServiceActionStore.allPath = profile.path }
export const Setup = flag => ({
  ...serviceSetup(flag),
  fetchData() { window.requestedVersions = flag },
  getNote: row => row.note ?? "",
})
const state = reactive({
  installed: profile.rows, isService: false,
  brew: [...profile.brew], brewFetching: false, port: [...profile.port], portFetching: false,
  async fetchBrew() { window.refreshed = "brew"; this.brew = [...profile.brew]; return true },
  async fetchPort() { window.refreshed = "port"; this.port = [...profile.port] },
})
const store = { LibUse: reactive({}), module: () => state, currentVersion: () => undefined }
export const BrewStore = () => {
  const managers = new URLSearchParams(location.search).get("managers") || "both"
  if (managers === "both") window.Server.BrewCellar = "/visual/Cellar"
  if (managers !== "missing") window.Server.MacPorts = "/visual/port"
  return store
}
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export const installedVersionNote = () => ""
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus)
function unavailable() { throw Error("Outside the read-only Ruby/Perl capture") }
export default { push: unavailable, inspect: unavailable, remove: unavailable }
