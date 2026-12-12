// Only preloaded snapshots and in-memory action recorders. No shell, editors or package operations.
import { createApp, reactive, ref } from "vue"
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
const aliases = reactive({})
const app = { ...baseStore(), envIndex: 1 }
app.config.setup.alias = aliases
export const AppStore = () => app
export const SetupStore = () => ({ isActive: false })
export const clipboard = { writeText(text) { window.copied = text } }
export const shell = { showItemInFolder(file) { window.revealed = file }, async openExternal(url) { window.link = url } }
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
  appStore: app,
  isInAppEnv: row => ServiceActionStore.isInAppEnv(row),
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

// Mount the pinned original dialogs. Their IPC boundary only updates the in-memory fixture.
import { AsyncComponentShow } from "./src/render/util/AsyncComponent"
if (profile.aliasDialogs) {
  const managed = ref(profile.rows[0].bin)
  ServiceActionStore.isInAppEnv = row => row.bin === managed.value
  ServiceActionStore.updatePath = row => { managed.value = row.bin === managed.value ? "" : row.bin }
  ServiceActionStore.showAlias = async item => {
    const dialog = await import("./src/render/components/ServiceManager/EXT/alias.vue")
    AsyncComponentShow(dialog.default, { item })
  }
  ServiceActionStore.setAlias = async (service, item, old) => {
    const rows = aliases[service.bin] ?? []
    aliases[service.bin] = rows.filter(row => row.id !== old?.id)
    if (item) aliases[service.bin].unshift({ ...item, id: item.id || "test-id" })
    return true
  }
}
