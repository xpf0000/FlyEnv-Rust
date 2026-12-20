import { computed, ref, shallowRef, h } from "vue"
import { AppStore as baseStore, I18nT as commonTranslation } from "./fixture-adapters.mjs"
import profiles from "./mysql-family-profiles.json"

const query = new URLSearchParams(location.search)
const family = query.get("family")
const rows = profiles[family].rows.map((row) => ({
  ...row,
  run: row.series === query.get("running"),
  running: false,
}))
const current = rows.find(row => row.series === query.get("selected"))
const dictionaries = import.meta.glob("./src/lang/en/{service,util}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  return parts.reduce((value, part) => value?.[part], dictionaries["./src/lang/en/" + group + ".json"]) ?? commonTranslation(key)
}
export const AppStore = () => {
  const store = baseStore()
  return { ...store, config: { ...store.config, server: { [family]: { current } } } }
}
export const BrewStore = () => ({
  module: () => ({ installed: rows, isService: false, fetchInstalled: async () => rows }),
  currentVersion: () => current,
})
export const AppModuleSetup = () => ({ tab: ref(0), checkVersion() {} })
export const MysqlStore = () => ({ all: [] })
export const MySQLManage = {
  init() {}, databaseRaw: [], userPassword: {}, databaseSaved: {}, backuping: {},
  async fetchDatabase() { return [] },
}
export const overlays = shallowRef([])
export const AsyncComponentSetup = () => ({ show: ref(true), closedFn() {} })
export function AsyncComponentShow(view, props) {
  if (!profiles.mysql.manage) throw Error("Unmeasured management window")
  overlays.value = [...overlays.value, h(view, props)]
  return Promise.resolve()
}
export function handleWriteHosts() { throw Error("Read-only capture") }
export const ServiceActionStore = { fetchPath() {}, pathSeting: {}, allPath: [], isInAppEnv: () => false }
export const Setup = () => ({
  fetching: ref(false), appStore: AppStore(), versions: ref(rows),
  versionRunning: computed(() => rows.some(row => row.running)),
  editingNoteKey: ref(undefined), editingNoteValue: ref(""), noteKey: row => row.bin,
  getNote: () => "", isInEnv: () => false, isInAppEnv: () => false, currentVersion: ref(current),
})
export default {}
