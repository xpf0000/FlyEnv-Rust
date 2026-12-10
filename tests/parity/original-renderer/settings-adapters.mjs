import { reactive } from "vue"

const dictionaries = import.meta.glob("./src/lang/{en,zh}/*.json", { eager: true, import: "default" })
export function I18nT(key, params = {}) {
  const [group, ...names] = key.split(".")
  const dict = dictionaries[`./src/lang/${document.documentElement.lang}/${group}.json`]
  const text = names.reduce((value, name) => value?.[name], dict) ?? key
  return text.replace(/\{(\w+)\}/g, (match, name) => params[name] ?? match)
}
const defs = import.meta.glob("./src/render/components/*/Module.ts", { query: "?raw", eager: true, import: "default" })
export const AppModules = Object.entries(defs).map(([file, def]) => {
  const literal = field => def.match(new RegExp("^\\s*" + field + ": '([^']+)'", "m"))?.[1]
  const translated = def.match(/^\s*label: \(\) => I18nT\('([^']+)'\)/m)?.[1]
  const typeFlag = literal("typeFlag")
  if (!typeFlag || !(translated || literal("label"))) throw Error("Unsupported module metadata in " + file)
  const platforms = def.match(/^\s*platform: \[([^\]]*)\]/m)?.[1]
  return { typeFlag, moduleType: literal("moduleType"), label: translated ? () => I18nT(translated) : literal("label"),
    platform: platforms?.split(",").map(value => value.trim().replaceAll("'", "")) }
})
const narrow = new URLSearchParams(location.search).get("theme") === "dark"
const flags = narrow ? { hosts: false, nginx: false } : { hosts: true, mkcert: true }
const state = reactive({ config: { setup: { common: { showItem: flags } }, moduleOnboardingVersion: 0 }, saveConfig: async () => {} })
export const AppStore = () => state
export const SetupStore = () => reactive({ tab: "module", isActive: false })
export const AppCustomerModule = { module: [], moduleCate: [] }
export const app = { completeModuleOnboarding: async request => { window.capturedRequest = JSON.parse(JSON.stringify(request)) } }
export const MessageError = message => { window.captureError = message }
const unavailable = () => { throw Error("Unavailable outside measured views") }
export const AsyncComponentShow = unavailable, ModuleCustomer = unavailable, uuid = unavailable
export default { push: unavailable, Dialog: unavailable }
