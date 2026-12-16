import fixtures from "./bun-deno-profiles.mjs"
import { reactive } from "vue"

const packs = import.meta.glob("./src/lang/{en,zh}/{base,common,setup,menu}.json",
  {eager: true, import: "default"})
export const AppI18n = () => ({global: {locale: document.documentElement.lang}})
export function I18nT(key, params = {}) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  const text = parts.reduce((val, item) => val?.[item], pack)
  if (typeof text !== "string") throw Error("Unexpected translation " + key)
  return text.replace(/\{(\w+)\}/g, (whole, n) => params[n] ?? whole)
}
const store = reactive({currentPage: "/setup"})
export const AppStore = () => store
export const shell = {}
const events = window.probe = {
  calls: [], errors: [], relaunch: [], reloads: 0, off: 0,
  hold: "market-list", empty: true, fail: "", reloadError: false,
}
window.addEventListener("unhandledrejection", e => events.errors.push(String(e.reason)))
window.FlyEnvNodeAPI = {
  ipcSendToMain(channel, arg) {
    if (channel !== "application:relaunch") throw Error("Unexpected relaunch")
    events.relaunch.push([channel,arg])
  },
}
export async function syncRendererPluginModules() {
  events.reloads++
  if (events.reloadError) throw Error("Preview hot sync failure")
}
const copy = data => JSON.parse(JSON.stringify(data))
const catalog = [...fixtures.official, ...fixtures.thirdParty].map(row => ({
  apiVersion: 1, compatible: true, ...row,
  artifact: {url:"https://example.invalid/"+row.id+".zip", sha256:"a".repeat(64)},
  source: fixtures.official.includes(row) ? "official" : fixtures.source,
  official: fixtures.official.includes(row),
}))
const sources = []
const installed = () => catalog.filter(row => row.installed).map(row => ({...row,version:row.installed}))
const item = id => {
  const row = catalog.find(row => row.id === id)
  if (!row) throw Error("Unknown plugin")
  return row
}
function answer(cmd,[arg,enabled]) {
  switch(cmd) {
    case "market-list": return events.empty ? [] : catalog.filter(row => row.official || sources.length)
    case "installed": return events.empty ? [] : installed()
    case "sources": return sources
    case "source-add":
      if (arg !== fixtures.source) throw Error("Unexpected source")
      sources.push({url:arg, official:false})
      return sources
    case "source-remove":
      if (arg !== fixtures.source) throw Error("Unexpected removal")
      sources.length = 0
      return sources
    case "install":
      Object.assign(item(arg.id), {installed:arg.version, enabled:true})
      return true
    case "toggle": item(arg).enabled = enabled; return true
    case "uninstall": item(arg).installed = null; return true
    default: throw Error("Unexpected command " + cmd)
  }
}
let seq = 0
const live = new Set()
export default {
  off(key) {
    if (!live.delete(key)) throw Error("Duplicate response " + key)
    events.off++
  },
  send(channel,...args) {
    const cmd = channel.replace(/^application:plugin-/,"")
    const key = "call-"+ ++seq
    live.add(key)
    events.calls.push([cmd,...copy(args)])
    return {key, then(done) {
      const response = cmd === events.fail ? {code:1,msg:"Preview request failed"}
        : {code:0,data:copy(answer(cmd,args))}
      const reply = () => queueMicrotask(()=>done(key,response))
      if (cmd === events.hold) {
        events.hold = ""
        events.resume = () => { delete events.resume; reply() }
        done(key,{code:200})
      } else reply()
    }}
  }
}
export { SetupStore } from "./src/render/components/Setup/store"
