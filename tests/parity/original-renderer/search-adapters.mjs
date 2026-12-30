import { computed, reactive, ref } from "vue"
import profile, { base } from "@proof/service-profiles"
import { AppStore as sharedApp } from "./common-adapters.mjs"
import { AsideSetup as isolatedAside, I18nT as translate, ServiceActionStore } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export { AppServiceModule } from "./service-adapters.mjs"
export { ServiceActionStore }
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
export class ModuleStaticItem {}
const packs = import.meta.glob("./src/lang/{en,zh}/{versionmanager,meilisearch,setup,base,aside,common,service}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}

const flag = profile.module
const app = sharedApp()
const installed = reactive(profile.rows)
const current = installed[0]
// ASide.ts observes the selected installation, including changes made by
// ServiceManager. Use the same reactive object as the real service table.
export const AsideSetup = () => {
  const appStore = app
  const brewStore = store
  /* selected service */
  return { ...isolatedAside(), serviceRunning, serviceFetching, serviceDisabled, serviceDisabledTooltip }
}
const condition = new URLSearchParams(location.search).get("condition")
if (condition === "busy") installed[1].running = true
app.config.server[flag] = { current: condition === "unselected" ? undefined : current }
app.config.setup.typesenseBrewInitiated = true
app.versionInitiated = condition !== "loading"
const state = reactive({ installed, installedFetched: true, isService: true, staticFetching: false,
  static: profile.static, brew: profile.brew, brewFetching: false,
  async fetchStatic() { this.static = profile.static }, async fetchBrew() { return true },
})
const store = { LibUse: reactive({}), module: () => state, currentVersion: () => current }
export const AppStore = () => app
export const BrewStore = () => store
export const MeiliSearchSetup = { dir: {}, init() {}, save() {} }
const denied = () => { throw Error("Outside search renderer fixture") }
export const chooseFolder = denied, setInstalledVersionNote = denied, installedVersionNoteKey = row => row.bin
ServiceActionStore.isInEnv = () => false
export const Setup = () => ({
  fetching: ref(false), appStore: app, versions: computed(() => installed),
  versionRunning: computed(() => installed.some(row => row.running)),
  editingNoteKey: ref(undefined), editingNoteValue: ref(""),
  noteKey: installedVersionNoteKey, getNote: () => "",
  isInEnv: () => false, isInAppEnv: () => false, currentVersion: ref(current),
  resetData: denied, showCustomDir: denied, serviceDo(action, item) { item.run = action !== "stop" },
})
const root = base + "/server/" + flag
const files = new Map([
  [root + "/meilisearch.toml", 'http_addr = "localhost:7700"\nenv = "development"\nlog_level = "INFO"\n'],
  [root + "/typesense-server.ini", "[server]\napi-port = 8108\n"],
  [root + "/zincsearch.env", "ZINC_SERVER_PORT=4080\n"],
])
if (current) {
  for (const name of ["elasticsearch.yml","jvm.options","log4j2.properties"])
    files.set(current.path + "/config/" + name, "# " + name + "\n")
  for (const name of [current.path + "/logs/elasticsearch.log", root + "/log/typesense.log",
    ...["out", "error"].map(stream => root + "/" + flag + "-" + current.version + "-start-" + stream + ".log")])
    files.set(name, "Search engine ready\n")
}
export const fs = {
  async existsSync(name) { return files.has(name) || name.includes("default") },
  async readFile(name) { return files.get(name) ?? "" },
  writeFile: denied, stat: denied,
}
export class FileWatcher { close() {} }
export const shell = { async openExternal(url) { window.lastUrl = url }, async openPath(path) { window.lastPath = path } }
export default { send: denied, push: denied, inspect: denied, remove: denied, off: denied }
