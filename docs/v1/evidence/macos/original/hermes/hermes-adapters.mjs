import { computed, createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { fixtureRoot } from "./bun-deno-profiles.mjs"
import { AppStore as baseStore, I18nT as translate } from "./fixture-adapters.mjs"

export { AppModuleSetup } from "./src/render/core/Module"
export { nativeTheme } from "./fixture-adapters.mjs"
export class ModuleCustomer {}
export class ModuleCustomerExecItem {}
const license = reactive({ isActive: false })
export const SetupStore = () => license
export const SdkmanSetup = {}
export const BrewSetup = {}
export const MacPortsSetup = {}
export const homebrewUpgrade = {
  busy: false,
  catalogs: {},
  async loadCatalog() {
    throw Error("offline")
  },
}
export function VueExtend(component, data) {
  const vm = createApp(component, data).use(ElementPlus).component("YbIcon", Icon)
  vm.config.globalProperties.$t = I18nT
  return vm
}
const packs = import.meta.glob(
  "./src/lang/{en,zh}/{base,common,menu,conf,log,host,service,util,versionmanager,mcp,skills,hermes}.json",
  { eager: true, import: "default" },
)
export function I18nT(key, params = {}) {
  const [group, ...parts] = key.split(".")
  const name = group
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + name + ".json"]
  const text = parts.reduce((v, k) => v?.[k], pack) ?? translate(key)
  return text.replace(/\{(\w+)\}/g, (whole, n) => params[n] ?? whole)
}
const query = new URLSearchParams(location.search)
const flag = query.get("module")
const store = reactive(baseStore())
store.currentPage = "/" + flag
store.config.setup.common = { showItem: {} }
store.config.setup.proxy = { on: false }
export const AppStore = () => store
export { BrewStore } from "./fixture-adapters.mjs"
const block = () => {
  throw Error("Outside offline capture")
}
import MarkdownIt from "markdown-it"
store.versionInitiated = true
const record = (window.hermesProbe = {
  requests: [],
  commands: [],
  opens: [],
  files: [],
  errors: [],
  installed: false,
  running: false,
})
window.addEventListener("unhandledrejection", (e) => record.errors.push(String(e.reason)))
const open = async (name) => {
  record.opens.push(name)
}
export const app = { getPath: async (key) => (key === "home" ? fixtureRoot : block()) }
export const md = new MarkdownIt()
export const clipboard = { writeText: block }
export const shell = { openPath: open, openExternal: open, showItemInFolder: open }
export const dialog = { showOpenDialog: block, showSaveDialog: block }
const root = fixtureRoot + "/.hermes"
const configs = {
  "config.yaml": "model:\n  default: preview-model\n  provider: preview\n",
  ".env": "PREVIEW_MODE=true\n",
  "SOUL.md": "# Preview assistant\n\nReview the current project.\n",
}
const logs = ["gateway", "hermes"].map((name) => ({ name, path: root + "/logs/" + name + ".log" }))
const skills = ["archive", "review", "format"].map((name, i) => ({
  name,
  category: ["utilities", "development", "writing"][i],
  source: ["builtin", "hub", "local"][i],
  trust: ["trusted", "community", "local"][i],
  isBuiltin: i === 0,
  isHub: i === 1,
  isLocal: i === 2,
  enabled: i !== 2,
}))
const files = new Map()
const configPaths = Object.fromEntries(
  Object.entries(configs).map(([name, text]) => {
    const p = root + "/" + name.trim()
    files.set(p, text)
    return [name.trim(), p]
  }),
)
for (const row of logs) files.set(row.path, "2026-01-01 10:00:00 INFO " + row.name + " started\n")
for (const row of skills)
  files.set(
    root + "/skills/" + row.category + "/" + row.name + "/SKILL.md",
    "# " + row.name + "\n\nReview project changes.\n\n- Check local changes\n- Summarize findings\n",
  )
export const fs = {
  async existsSync(p) {
    return files.has(p)
  },
  async readFile(p) {
    if (!files.has(p)) block()
    record.files.push(p)
    return files.get(p)
  },
  async stat(p) {
    if (!files.has(p)) block()
    return { size: files.get(p).length }
  },
  writeFile: block,
}
export class FileWatcher {
  close() {}
}
const catalog = (source, page) =>
  Array.from({ length: 3 }, (_, i) => ({
    name: ["check", "plan", "read"][i] + "-" + page,
    source,
    num: i + 1,
    trust: "community",
    description: ["Run project checks", "Plan the next step", "Read local notes"][i],
  }))
const sessions = ["Review changes", "Project overview", "Test report"].map((name, i) => ({
  name,
  id: "session-00" + (i + 1),
  src: i ? "cli" : "gateway",
  lastActive: "2026-01-0" + (i + 1),
}))
function reply(method, [a, b, c]) {
  switch (method) {
    case "checkInstalled":
      return { installed: record.installed, version: record.installed ? "Hermes Agent v1.2.3" : "" }
    case "getConfigPath":
      return configPaths
    case "getGatewayStatus":
      return { isRunning: record.running }
    case "startGateway":
      record.running = !record.failGateway
      return true
    case "stopGateway":
      record.running = false
      return true
    case "getLogFiles":
      return logs
    case "listSessions":
      return sessions
    case "listInstalledSkills":
      return structuredClone(skills)
    case "getSkillConfig":
      return { disabled: ["format"] }
    case "setSkillConfig":
      return true
    case "browseSkills":
      return { list: catalog(c, a), total: 43, totalPages: Math.ceil(43 / b), currentPage: a }
    case "searchSkills":
      return catalog("official", 1).filter((item) => item.name.includes(a))
    case "inspectSkill":
      return "Skill: " + a + "\nSource: official\n\nRun project checks"
    case "openSkillsDir":
      return root + "/skills"
    default:
      throw Error("Unexpected method " + method)
  }
}
let seq = 0,
  print
export default {
  off() {},
  on(channel) {
    if (channel !== "NodePty:data:visual") block()
    return {
      then(done) {
        print = (s) => done(channel, s)
      },
    }
  },
  sendSensitive(channel, key, data) {
    if (channel !== "NodePty:write" || key !== "visual") block()
    record.commands.push(data)
    print(data)
    return { key: "write" }
  },
  send(channel, method, ...args) {
    const key = "fixture-" + ++seq
    record.requests.push(channel === "app-fork:hermes" ? [method, ...args] : [channel])
    return {
      key,
      then(done) {
        const finish = (data, code = 0) => queueMicrotask(() => done(key, { code, data }))
        if (channel === "app-fork:hermes") {
          const data = reply(method, args)
          const respond = () => finish(data, method === "startGateway" && record.failGateway ? 1 : 0)
          if (method === record.hold)
            record.resume = () => {
              record.hold = ""
              respond()
            }
          else respond()
        } else if (channel === "NodePty:init") finish("visual")
        else if (method === "visual" && channel === "NodePty:exec") {
          record.commands.push(...args[0])
          print(args[0].join("\r\n") + "\r\n")
          record.finish = () => {
            print("Done\r\n")
            finish(true)
          }
        } else if (method === "visual" && ["NodePty:resize", "NodePty:stop"].includes(channel))
          finish(true)
        else throw Error("Unexpected channel " + channel)
        return { catch() {} }
      },
    }
  },
  push: block,
  inspect: block,
  remove: block,
}
