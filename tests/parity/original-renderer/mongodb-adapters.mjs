import { AppStore, BrewStore as shared } from "./common-adapters.mjs"
import { ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
import profile from "@proof/service-profiles"
export * from "./common-adapters.mjs"
export { default } from "./common-adapters.mjs"

const packs = import.meta.glob("./src/lang/{en,zh}/{versionmanager,setup,host}.json", {eager:true, import:"default"})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}
export class ModuleCustomer {}
export class ModuleStaticItem {}
export const installedVersionNoteKey = row => row.bin
const readonly = () => { throw Error("Outside MongoDB read-only snapshot") }
export const setInstalledVersionNote = readonly
ServiceActionStore.isInEnv = () => false
export const BrewStore = () => {
  const store = shared()
  const state = store.module("mongodb")
  state.installedFetched = true
  state.fetchInstalled = async () => true
  store.currentVersion = flag => AppStore().config.server[flag]?.current
  return store
}
export const root = "/private/tmp/flyenv-mongodb-preview"
const files = new Map([
  ["/static/tmpl/mongodb.conf", profile.template],
  [root + "/mongodb-7.0.conf", profile.template.replace("##DB-PATH##", JSON.stringify(root + "/data-7.0"))],
  [root + "/mongodb-7.0.log", "Waiting for connections\n"],
])
export const fs = {
  async existsSync(file) { return files.has(file) },
  async readFile(file) {
    if (!files.has(file)) throw Error("Unexpected file " + file)
    return files.get(file)
  },
  stat: readonly, writeFile: readonly,
}
export class FileWatcher { close() {} }
