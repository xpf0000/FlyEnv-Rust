import { reactive, createApp } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent"
import { I18nT as translate } from "./service-adapters.mjs"
import { AppStore } from "./common-adapters.mjs"
export * from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}

const packs = import.meta.glob("./src/lang/{en,zh}/{host,setup,nodejs}.json", {
  eager: true,
  import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}
export const VueExtend = (component, data) =>
  createApp(component, data).use(ElementPlus).component("YbIcon", Icon)

const typeFlag = new URLSearchParams(location.search).get("language")
const [exe, runCommand, ...versions] = {
  node: ["node", "node server.js", "22.14.0", "20.19.0"],
  python: ["python3", "python3 -m http.server 3000", "3.13.2", "3.12.9"],
  golang: ["go", "go run .", "1.24.1", "1.23.7"],
}[typeFlag]
const base = "/private/tmp/flyenv-projects/" + typeFlag + "/"
const installed = [...versions, "0.0.1"].map((version, i) => {
  const path = base + version
  return { version, path, typeFlag, enable: i !== 2, bin: path + "/bin/" + exe }
})
export const BrewStore = () => ({ module: () => ({ installed }), currentVersion: () => installed[0] })
const project = installed.slice(0, 2).map(({ version, path, bin }, i) => ({
  id: typeFlag + "-" + i, typeFlag, path: base + (i ? "worker" : "api"),
  isService: i === 0, comment: i ? "CLI worker" : "Local API",
  binVersion: version, binPath: path, binBin: bin,
  runCommand: i ? "" : runCommand, runFile: "", commandType: "command",
  projectPort: 3000, additionalProjectPorts: i ? [] : [4000, 5000],
  configPath: [], logPath: [], pidPath: "", isSudo: false,
  envVarType: "none", envVar: "", envFile: "", runInTerminal: false,
  state: { running: false, isRun: false, pid: "" },
}))

async function showForm(item) {
  const module = await import("./src/render/components/LanguageProjects/ProjectEdit.vue")
  return AsyncComponentShow(module.default, { typeFlag, isEdit: !!item, edit: item || {} })
}
const store = reactive({
  project, fetching: false, search: "",
  addProject: () => showForm(),
  action(item, index, action) {
    if (action !== "edit") throw Error("Outside read-only project replay")
    return showForm(item)
  },
  saveProject() { window.order = store.project.map(p => p.id) },
})
window.fixture = store
export function ProjectSetup(flag) {
  if (flag !== typeFlag) throw Error(flag)
  return store
}

const packageFile = project[0].path + "/package.json"
const documents = new Map()
if (new URLSearchParams(location.search).has("documents")) {
  const item = project[0]
  const file = (name, suffix, value) => {
    const path = item.path + "/" + suffix
    documents.set(path, value)
    return { name, path }
  }
  item.comment = "Private project 0"
  item.configPath = [
    file("First", "first.ini", "project 0 first.ini\n"),
    file("Second", "second.ini", "active=1\n"),
    file("External", "external.ini", "external\n"),
  ]
  item.logPath = [file("Audit", "audit.log", "project 0 audit.log\n")]
  documents.set("/service-proof/module-customer/" + item.id + "-error.log", "stderr for 0\n")
  window.openProjectFile = async kind => {
    const view = kind === "config"
      ? await import("./src/render/components/LanguageProjects/ConfigViewer.vue")
      : await import("./src/render/components/LanguageProjects/LogViewer.vue")
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    AsyncComponentShow(view.default, { item })
  }
}
export class FileWatcher {
  constructor(path) {
    if (!documents.has(path)) throw Error("Unexpected watcher")
  }
  close() {}
}
export const fs = {
  async existsSync(path) { return path === packageFile || documents.has(path) },
  async readFile(path) {
    if (documents.has(path)) return documents.get(path)
    if (path !== packageFile) throw Error("Unexpected file")
    return JSON.stringify({
      scripts: { dev: "node server.js", test: "node --test" },
      dependencies: { express: "^4.21.1" },
      devDependencies: { typescript: "^5.7.0" },
    })
  },
}
export default {
  send(channel, action, file) {
    if (channel !== "app-fork:node" || action !== "packageJsonUpdate" || file !== packageFile)
      throw Error("Outside read-only package replay")
    return { then: done => done("fixture", { code: 0, data: { express: "^5.1.0" } }) }
  },
  off() {},
}
