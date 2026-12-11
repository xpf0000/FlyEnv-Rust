import { computed, ref } from "vue"
import savedRows from "./elasticsearch-rows.json"
import { AppStore as baseStore, I18nT as commonTranslation } from "./fixture-adapters.mjs"
const dictionaries = import.meta.glob("./src/lang/en/{service,util}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  return parts.reduce((value, part) => value?.[part], dictionaries[`./src/lang/en/${group}.json`]) ?? commonTranslation(key)
}
const selected = Number(new URLSearchParams(location.search).get("selected"))
const current = savedRows[selected]
const rows = savedRows.map(row => ({...row, run: row.bin === current.bin})).reverse()
export const AppModuleSetup = () => ({ tab: ref(0), checkVersion() {} })
export const AppStore = () => {
  const store = baseStore()
  return { ...store, config: { ...store.config, server: { elasticsearch: { current } } } }
}
export const BrewStore = () => ({ module: () => ({ installed: rows, isService: true }), currentVersion: () => current })
export const ServiceActionStore = { pathSeting: {}, allPath: [], isInAppEnv: () => false }
export const Setup = () => ({
  fetching: ref(false), appStore: AppStore(), versions: ref(rows), versionRunning: computed(() => rows.some(r => r.running)),
  currentVersion: ref(current), editingNoteKey: ref(), editingNoteValue: ref(""),
  noteKey: row => row.bin, getNote: () => "", isInEnv: row => row.inEnvironment, isInAppEnv: () => false,
})
export default {}
