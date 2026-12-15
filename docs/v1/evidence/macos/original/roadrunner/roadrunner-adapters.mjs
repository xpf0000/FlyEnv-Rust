import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import RoadRunnerEdit from "./src/render/components/RoadRunner/ProjectEdit.vue"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent"
import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"
import profile from "@proof/service-profiles"
import { AppStore as baseStore, Setup as serviceSetup, ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
export { AppModuleSetup, ServiceActionStore } from "./service-adapters.mjs"
export { nativeTheme, FileWatcher } from "./fixture-adapters.mjs"

const dictionaries = import.meta.glob("./src/lang/{en,zh}/{nodejs,host,versionmanager,setup}.json", {
  eager: true, import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const name = "./src/lang/" + document.documentElement.lang + "/" + group + ".json"
  return parts.reduce((value, part) => value?.[part], dictionaries[name]) ?? translate(key)
}

function unavailable() { throw Error("Outside the offscreen RoadRunner probe") }
export default { push: unavailable, send: unavailable, inspect: unavailable, remove: unavailable }
export const AppStore = () => app
const app = reactive({ ...baseStore(), versionInitiated: true, currentPage: "/roadrunner", envIndex: 1 })
app.config.setup.alias = {}
app.config.setup.common = { showItem: {} }
export const SetupStore = () => ({ isActive: false })
export const ProjectItem = {}
export const Project = {}
export const clipboard = { writeText(text) { window.copied = text } }
export const shell = {
  async openExternal(url) { window.link = url },
  async showItemInFolder(path) { window.revealed = path },
}
export const MessageError = message => { window.probeError = message }
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus).use(PoperFix).component("YbIcon", Icon)

const files = new Set(profile.projects.flatMap(project => project.configPath.map(config => config.path)))
export const fs = { existsSync: async file => files.has(file),
  async readFile(file) {
    if (!files.has(file)) unavailable()
    return "http:\n  address: 127.0.0.1:38081\n"
  },
}
export const dialog = { showOpenDialog: unavailable }
const projects = reactive({
  search: "", fetching: false, project: [],
  addProject() { return openForm(false, {}) },
  action(row, _index, action) {
    if (action !== "edit") unavailable()
    return openForm(true, row)
  },
})
const openForm = async (isEdit, edit) => {
  window.submitted = await AsyncComponentShow(RoadRunnerEdit, { isEdit, edit, typeFlag: profile.module })
}
export const ProjectSetup = () => projects
window.showProjects = () => { projects.project = structuredClone(profile.projects) }

ServiceActionStore.isInAppEnv = row => row.bin === profile.rows[0].bin
export const Setup = flag => ({
  ...serviceSetup(flag), appStore: app,
  isInAppEnv: row => ServiceActionStore.isInAppEnv(row),
  fetchData() { window.requestedVersions = flag },
  getNote: row => row.note ?? "",
})

const releases = profile.static.map(entry => new ModuleStaticItem(entry))
const state = reactive({
  installed: profile.rows, isService: false,
  static: [...releases], staticFetching: false, sdkman: [],
  fetchStatic() { this.static = [...releases] },
  async fetchInstalled() { return this.installed },
})
const versions = { LibUse: reactive({}), module: flag => flag === "php" ? { installed: profile.php } : state, currentVersion: () => undefined }
export const BrewStore = () => versions
export const BrewSetup = {}
export const MacPortsSetup = {}
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = unavailable
export const installedVersionNote = () => ""
