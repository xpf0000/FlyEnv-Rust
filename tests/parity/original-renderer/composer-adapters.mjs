import { ref } from "vue"
import { ServiceActionStore } from "./service-adapters.mjs"
import { BrewStore as shared } from "./common-adapters.mjs"
import profile from "@proof/service-profiles"
export * from "./common-adapters.mjs"
export { default } from "./common-adapters.mjs"

export const AppModuleSetup = () => ({ tab: ref(3) })
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = () => { throw Error("Read-only snapshot") }
export class ModuleStaticItem {}
const php = { installed: [
  { version: "8.4.23", path: "/opt/local", phpBin: "/opt/local/bin/php84" },
  { version: "8.3.32", path: "/private/tmp/flyenv-composer/php/8.3.32" },
] }
export const BrewStore = () => {
  const store = shared()
  const state = store.module(profile.module)
  state.static = profile.static
  state.installedFetched = true
  state.fetchInstalled = async () => true
  return { ...store, module: flag => flag === "php" ? php : state }
}
ServiceActionStore.isInEnv = row => profile.path.includes(row.bin.slice(0, row.bin.lastIndexOf("/")))
// The shared recorder normally handles a single alias. Allocate independent IDs here.
const save = ServiceActionStore.setAlias
let sequence = 0
ServiceActionStore.setAlias = (service, item, old) =>
  save(service, item && { ...item, id: item.id || "composer-" + ++sequence }, old)
