import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"
import profile from "@proof/service-profiles"
import { AppStore as baseStore, Setup as serviceSetup, ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
export { AppModuleSetup, ServiceActionStore } from "./service-adapters.mjs"
export { nativeTheme, FileWatcher } from "./fixture-adapters.mjs"

const dictionaries = import.meta.glob("./src/lang/{en,zh}/{flutter,common,host,versionmanager,setup}.json", {
  eager: true, import: "default",
})
import { applyLanguagePayload, I18nT as originalI18n } from "./src/lang/runtime"
let loaded = false
export function I18nT(key, ...args) {
  if (key.startsWith("flutter.")) {
    if (!loaded) {
      const messages = locale => ({ flutter: dictionaries["./src/lang/" + locale + "/flutter.json"] })
      const locale = document.documentElement.lang
      applyLanguagePayload({ locale, fallbackLocale: "en", messages: messages(locale), fallbackMessages: messages("en") })
      loaded = true
    }
    return originalI18n(key, ...args)
  }
  const [group, ...parts] = key.split(".")
  const name = "./src/lang/" + document.documentElement.lang + "/" + group + ".json"
  return parts.reduce((value, part) => value?.[part], dictionaries[name]) ?? translate(key)
}

function unavailable() { throw Error("Outside the offscreen Flutter probe") }
export default { push: unavailable, off() {}, send(owner, op) {
    if (owner !== "app-fork:flutter" || !profile.responses[op]) throw Error("Unexpected call " + op)
    return { then(cb) { queueMicrotask(() => cb(op, { code: 0, data: structuredClone(profile.responses[op]) })) } }
  }, inspect: unavailable, remove: unavailable }
export const AppStore = () => app
const app = reactive({ ...baseStore(), versionInitiated: true, currentPage: "/flutter", envIndex: 1 })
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

export const MessageSuccess = unavailable
export const dialog = { showOpenDialog: unavailable }
export const fs = {}
const projects = reactive({ search: "", fetching: false, project: [], addProject: unavailable, action: unavailable })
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
const versions = { LibUse: reactive({}), module: () => state, currentVersion: () => undefined }
export const BrewStore = () => versions
export const BrewSetup = {}
export const MacPortsSetup = {}
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = unavailable
export const installedVersionNote = () => ""

window.missingSDK = () => {
  const ready = profile.responses.androidReadiness
  ready.env.ANDROID_HOME = ""
  ready.summary = { total: 7, passed: 1, failed: 6 }
  for (const row of ready.checks) {
    if (row.key !== "java") Object.assign(row, { ok: false, value: "Not found" })
  }
  profile.responses.androidDevices = { devices: [], summary: { total: 0 } }
}
