import { markRaw, reactive, ref } from "vue"
import { BrewStore as shared } from "./common-adapters.mjs"
import { I18nT as translate } from "./service-adapters.mjs"
import { HomebrewUpgradeController } from "./src/render/components/VersionManager/brew/UpgradeController"
import { BrewSetup } from "./src/render/components/VersionManager/brew/setup"
import XTerm from "./src/render/util/XTerm"
export * from "./common-adapters.mjs"

const packs = import.meta.glob("./src/lang/{en,zh}/{host,versionmanager}.json", { eager: true, import: "default" })
export function I18nT(key, options = {}) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  const value = parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
  return value.replace(/\{(\w+)\}/g, (s, k) => options[k] ?? s)
}

export const AppModuleSetup = () => ({tab: ref(3)})
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = () => { throw Error("Read-only snapshot") }
export class ModuleStaticItem {}
const data = reactive({
  composer: {brew: [{name:"composer",version:"2.9.0",installed:true}]},
  php: {brew: [
    {name:"php",version:"8.5.12",installed:true},
    {name:"php@8.4",version:"8.4.23",installed:false},
    {name:"shivammathur/php/php@8.4",version:"8.4.23",installed:true},
  ]},
})
const sources = reactive({composer:"brew", php:"brew"})
export const BrewStore = () => ({...shared(), LibUse:sources, module:flag => data[flag]})
const row = (name, versions, version, affected = []) => {
  const prefix = "/opt/homebrew", cellar = prefix + "/Cellar"
  const rack = name.split("/").at(-1)
  return {
    formula: name.includes("/") ? name : "homebrew/core/" + name,
    tap: name.includes("/") ? "shivammathur/php" : "homebrew/core",
    identity: {bin:prefix+"/bin/brew", prefix, cellar, arch:"arm64"},
    installedVersions:versions, availableVersion:version,
    kegs:versions.map(v=>cellar+"/"+rack+"/"+v), affectedRacks:[rack,...affected].map(x=>cellar+"/"+x),
    eligible:true, outdated:true, pinned:false, fingerprint:"installed-kegs",
  }
}
const rows = {
  composer:row("composer",["2.8.7"],"2.9.0"),
  php:row("php",["8.4.1","8.4.2"],"8.5.12",["mariadb","icu4c@78"]),
  "shivammathur/php/php@8.4":{...row("shivammathur/php/php@8.4",["8.4.22"],"8.4.23"),eligible:false,pinned:true,reason:"pinned"},
}
const php = [{module:"php",item:{version:"8.4.2",pid:1234,bin:"/opt/homebrew/Cellar/php/8.4.2/sbin/php-fpm"}}]
const record = window.record = { commands:[], input:[], stops:[], keep:[] }
let resolveCommand, resolveRefresh, notifyData
let targets = []
let nextId = 0
// XTerm's relative IPC import is intercepted only here. No actual PTY or brew.
export default {
  off() {},
  on(channel) {
    if (!channel.startsWith("NodePty:data:")) throw Error(channel)
    return {then(handler) { notifyData = handler }}
  },
  sendSensitive(channel,key,value) {
    if (channel !== "NodePty:write") throw Error(channel)
    record.input.push(value)
    return {key}
  },
  async send(channel,key) {
    if (channel === "NodePty:stop") record.cancel = true
    else if (channel !== "NodePty:resize") throw Error(channel)
    return key
  },
}

export const homebrewUpgrade = reactive(new HomebrewUpgradeController({
  async call(method,args,progress) {
    if (method === "getUpgradeCatalog") return {rows:args[0].map(name=>rows[name]), failures:[]}
    if (method === "prepareUpgrade") {
      targets = args[0] === "php" ? php : []
      return {previewId:"private-preview-" + ++nextId,module:args[0],snapshot:rows[args[1]],targets}
    }
    if (method === "beginUpgrade") {
      record.keep.push(args[1])
      return {operationId:"memory",targets}
    }
    if (method === "executeUpgrade" || method === "packageOperation") {
      const action = method === "executeUpgrade" ? "upgrade" : args[0]
      record.commands.push([method,...args])
      progress({terminalId:"proof"})
      notifyData("proof", "fixture "+action+" TTY\r\n")
      return new Promise(resolve => {
        resolveCommand = (outcome, canceled) => resolve({operationId:"memory",action,outcome,canceled,logs:""})
      })
    }
    throw Error(method)
  },
  terminal:{
    open(){ BrewSetup.xterm = markRaw(new XTerm()) },
    attach(key,onData){ void BrewSetup.xterm.mount(undefined,{key,onData}) },
    stop(){ return BrewSetup.xterm.stop() },
    end(){ BrewSetup.xterm.end = true },
    close(){ BrewSetup.xterm.destroy(); BrewSetup.xterm = undefined },
  },
  async stop(item){ record.stops.push(item.item.bin); return true },
  refresh(){ return new Promise(resolve => { resolveRefresh = resolve }) },
  notify(){},
}))
window.proof = {
  background(){ return BrewSetup.xterm.xterm.options.theme.background },
  complete(outcome, canceled=false){ resolveCommand(outcome, canceled) },
  refreshed(){ resolveRefresh() },
  catalog(flag, changes, error="") {
    const current = homebrewUpgrade.catalogs[flag]
    Object.assign(current.rows["homebrew/core/"+flag], changes)
    current.error = error
  },
}
