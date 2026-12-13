import profile from "@proof/service-profiles"
import { BrewStore as shared } from "./common-adapters.mjs"
import { ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export { default } from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}
export class ModuleStaticItem {}
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = () => { throw Error("Read-only snapshot") }

const packs = import.meta.glob("./src/lang/{en,zh}/{nodejs,host,versionmanager,setup}.json", {
  eager: true, import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}
export const BrewStore = () => {
  const store = shared()
  const state = store.module(profile.module)
  if (!state.static) {
    Object.assign(state, {
      static: profile.static, sdkman: profile.sdkman, installedFetched: true,
      staticFetching: false, sdkmanFetching: false,
    })
  }
  return store
}
ServiceActionStore.isInEnv = row => profile.path.includes(row.bin.slice(0, row.bin.lastIndexOf("/")))
ServiceActionStore.isInAppEnv = row => row.bin === profile.rows[0].bin
