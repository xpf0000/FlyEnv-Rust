import { reactive, createApp } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent"
import { I18nT as translate } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}

const packs = import.meta.glob("./src/lang/{en,zh}/{host,php,setup,nodejs}.json", {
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

const base = "/private/tmp/flyenv-php/"
const installed = ["8.4.23", "8.3.32", "8.2.0"].map((version, i) => {
  const path = base + "php-" + version
  return {
    version, path, typeFlag: "php", enable: i !== 2,
    bin: path + "/sbin/php-fpm",
    // Deliberately distinct from the fallback to test both branches of CLI selection.
    phpBin: i === 0 ? path + "/bin/php84" : undefined,
  }
})
export const BrewStore = () => ({ module: () => ({ installed }) })
const project = installed.slice(0, 2).map(({ version, path, phpBin }, i) => ({
  id: "php-" + i, typeFlag: "php", path: base + (i ? "worker" : "site"),
  isService: i === 0, comment: i ? "CLI worker" : "PHP site",
  binVersion: version, binPath: path, binBin: phpBin ?? path + "/bin/php",
  runCommand: i ? "" : "php -S 127.0.0.1:8080", runFile: "", commandType: "command",
  projectPort: i ? 3000 : 8080, additionalProjectPorts: i ? [] : [8081],
  configPath: [], logPath: [], pidPath: "", isSudo: false,
  envVarType: "none", envVar: "", envFile: "", runInTerminal: false,
  state: { running: false, isRun: false, pid: "" },
}))

async function showForm(item) {
  const module = await import("./src/render/components/LanguageProjects/ProjectEdit.vue")
  return AsyncComponentShow(module.default, { typeFlag: "php", isEdit: !!item, edit: item || {} })
}
const store = reactive({
  project, fetching: false, search: "",
  addProject: () => showForm(),
  action(item, index, action) {
    if (action !== "edit") throw Error("Outside read-only PHP project replay")
    return showForm(item)
  },
})
export function ProjectSetup(flag) {
  if (flag !== "php") throw Error(flag)
  return store
}
export { default } from "./common-adapters.mjs"
