// The real module pages own tab order, tables, search, source selection and copy actions.
import { createApp, reactive } from "vue"
import ElementPlus from "element-plus"
import profile from "@proof/service-profiles"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import nodejs from "./src/lang/en/nodejs.json"
import setup from "./src/lang/en/setup.json"
import host from "./src/lang/en/host.json"
import versions from "./src/lang/en/versionmanager.json"
import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"
import { AppStore as baseStore, Setup as serviceSetup, I18nT as commonTranslation } from "./service-adapters.mjs"
export { AppModuleSetup } from "./service-adapters.mjs"
import { fs as readOnly } from "./fixture-adapters.mjs"
export { nativeTheme } from "./fixture-adapters.mjs"
export const dialog = {
  async showOpenDialog({ properties }) {
    if (!profile.projectEdit || !window.pickFile) unavailable()
    window.pickerOptions = properties
    const file = window.pickFile
    delete window.pickFile
    return { canceled: false, filePaths: [file] }
  },
}

// Read-only test project files. The selected binary lives in its version root.
const first = profile.projectActions && profile.projects[0]
const envPath = first && first.path + "/.flyenv"
const logPath = profile.log && "/service-proof/module-customer/" + profile.log.id + "-out.log"
export const fs = {
  ...readOnly,
  existsSync: file => file === envPath || file === logPath || readOnly.existsSync(file),
  async readFile(file) {
    if (file === envPath) {
      window.envRead = file
      return '#!/bin/zsh\nexport PATH="' + first.binPath + ':$PATH" #FlyEnv-ID-' + first.id
    }
    if (file !== logPath) return readOnly.readFile(file)
    window.logRead = file
    return profile.log.text
  },
}
export class FileWatcher {
  constructor(file) { if (file !== logPath) unavailable() }
  close() {}
}

const runtime = profile.module
const bun = runtime === "bun"
const title = bun ? "Bun" : "Deno"
export function I18nT(key) {
  const [group, name] = key.split(".")
  if (group === "nodejs") return nodejs[name] ?? key
  if (group === "setup") return key.split(".").slice(1).reduce((v, k) => v?.[k], setup) ?? key
  if (group === "host") return host[name] ?? key
  if (group === "versionmanager") return versions[name] ?? key
  return commonTranslation(key)
}
export const AppStore = () => {
  const store = baseStore()
  if (profile.log || profile.projectActions) store.editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
  return { ...store, envIndex: 1 }
}
export const SetupStore = () => ({ isActive: false })
export const clipboard = { writeText(text) { window.copied = text } }
export const shell = { async openExternal(url) { window.link = url } }
export const Setup = flag => ({
  ...serviceSetup(flag),
  fetchData() { window.requestedVersions = flag },
  getNote: row => row.note ?? "",
})
const projects = reactive({
  search: "", fetching: false,
  saveProject() { window.sortedPaths = this.project.map(row => row.path) },
  project: profile.projects.map(row => ({
    ...row,
    state: { isRun: false, running: false, ...row.state },
  })),
})
// Project.ts normally consumes the result and runs service and file operations.
if (profile.projectEdit) {
  projects.addProject = () => window.openForm(false, {})
  projects.action = (row, index, action) => {
    if (action !== "edit") unavailable()
    window.openForm(true, row)
  }
}
export const ProjectSetup = () => projects
export const Project = {}
export const ProjectItem = {}
export const MessageError = message => { window.projectError = message }

// mac/arm API rows. These are separate from externally discovered binaries.
const catalog = bun ? ["1.4.5", "1.3.14", "1.2.23", "1.1.45", "1.0.36"]
  : ["2.9.9", "2.8.3", "2.7.14", "2.6.10", "2.5.7", "2.4.5", "2.3.7", "2.2.15", "2.1.14", "2.0.6"]
const releases = catalog.map(version => {
  const appDir = "/visual/app/" + runtime + "/" + version
  const url = bun ? "https://github.com/oven-sh/bun/releases/download/bun-v" + version + "/bun-darwin-aarch64.zip"
    : "https://github.com/denoland/deno/releases/download/v" + version + "/deno-aarch64-apple-darwin.zip"
  return new ModuleStaticItem({ name: title + "-" + version, version, url, typeFlag: runtime,
    appDir, bin: appDir + "/" + runtime, installed: profile.staticInstalled.includes(version) })
})
const state = reactive({
  installed: profile.rows, isService: false,
  static: [...releases], staticFetching: false,
  brew: bun ? [] : [{ name: "deno", version: profile.brewVersion, installed: false }], brewFetching: false,
  fetchStatic() { this.static = [...releases] },
  async fetchInstalled() { return this.installed },
})
const store = { LibUse: reactive({}), module: () => state, currentVersion: () => undefined }
export const BrewStore = () => {
  window.Server.BrewCellar = "/visual/Cellar"
  return store
}
export const SdkmanSetup = {}
export const homebrewUpgrade = { busy: false, catalogs: {}, async loadCatalog() {} }
export const installedVersionNote = () => ""
function unavailable() { throw Error("Outside the read-only runtime capture") }
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus).use(PoperFix).component("YbIcon", Icon)
export default { push: unavailable, inspect: unavailable, remove: unavailable }
