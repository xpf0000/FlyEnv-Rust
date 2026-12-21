import ElementPlus from "element-plus"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import { createApp, computed, reactive, ref } from "vue"
import profiles from "./postgresql-profiles.json"
import { AppStore as baseStore, I18nT as commonTranslation } from "./fixture-adapters.mjs"

const query = new URLSearchParams(location.search)
const selected = query.get("selected")
const running = query.get("running")
const dictionaries = import.meta.glob("./src/lang/{en,zh}/{util,service,postgresql,php}.json", {
  eager: true,
  import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const dict = dictionaries["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((entry, part) => entry?.[part], dict) ?? commonTranslation(key)
}
const rows = profiles.rows.map((row) => ({
  ...row,
  run: row.version.split(".")[0] === running,
  running: false,
}))
const current = rows.find((row) => row.version.split(".")[0] === selected)
const tab = ref(0)
export const AppModuleSetup = () => ({ tab, checkVersion() {} })
export const AppStore = () => {
  const store = baseStore()
  return { ...store, config: { ...store.config, server: { postgresql: { current } } } }
}
export const BrewStore = () => ({
  module: () => ({ installed: rows, isService: false }),
  currentVersion: () => current,
})
export const PostgreSqlSetup = reactive({
  async init() {},
  dir: Object.fromEntries(rows.map((row) => [row.bin, row.directory])),
  // Only mutate fixture state; the original computed setter calls this on choosing a directory.
  save() {
    window.profileSaves++
  },
})
export const chooseFolder = async () => "/read-only-fixture/chosen"
export const ServiceActionStore = { fetchPath() {}, pathSeting: {}, allPath: [], isInAppEnv: () => false }
export const Setup = () => ({
  fetching: ref(false),
  appStore: AppStore(),
  versions: ref(rows),
  versionRunning: computed(() => rows.some((row) => row.running)),
  editingNoteKey: ref(undefined),
  editingNoteValue: ref(""),
  noteKey: (row) => row.bin,
  getNote: () => "",
  isInEnv: () => false,
  isInAppEnv: () => false,
  currentVersion: ref(current),
})
export default {}

export function VueExtend(component, props) {
  window.extensionBin = props.version.bin
  return createApp(component, props).use(ElementPlus).component("YbIcon", Icon)
}
