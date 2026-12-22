import { computed, ref } from "vue"
import savedRows from "./mailpit-rows.json"
import { AppStore as baseStore, I18nT as commonTranslation } from "./fixture-adapters.mjs"
const dictionaries = import.meta.glob("./src/lang/{en,zh}/{service,util}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  return parts.reduce((value, part) => value?.[part], dictionaries[`./src/lang/${document.documentElement.lang}/${group}.json`]) ?? commonTranslation(key)
}
const stopped = new URLSearchParams(location.search).get("state") === "stopped"
const single = new URLSearchParams(location.search).has("single")
const rows = savedRows.filter((_, i) => !single || !i).map(row => ({...row, run: !stopped && row.run}))
const current = single ? rows[0] : rows[savedRows.findIndex(row => row.run)]
export const AppModuleSetup = () => ({ tab: ref(0), checkVersion() {} })
export const AppStore = () => {
  const store = baseStore()
  return { ...store, config: { ...store.config, server: { mailpit: { current } } } }
}
export const BrewStore = () => ({ module: () => ({ installed: rows, isService: true }), currentVersion: () => current })
export const ServiceActionStore = { pathSeting: {}, allPath: [], isInAppEnv: () => false }
export const Setup = () => ({
  fetching: ref(false), appStore: AppStore(), versions: ref(rows), versionRunning: computed(() => rows.some(r => r.running)),
  currentVersion: ref(current), editingNoteKey: ref(), editingNoteValue: ref(""),
  noteKey: row => row.bin, getNote: () => "", isInEnv: row => row.inEnvironment, isInAppEnv: () => false,
})
export default {}
