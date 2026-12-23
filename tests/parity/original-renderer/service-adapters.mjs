import { computed, ref } from "vue"
import profiles from "@proof/service-profiles"
import { AppStore as baseStore, I18nT as commonTranslation } from "./fixture-adapters.mjs"

const query = new URLSearchParams(location.search)
const selected = query.get("selected")
const running = query.get("running")
const dictionaries = import.meta.glob("./src/lang/{en,zh}/{util,service,apache}.json", {
  eager: true,
  import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const dict = dictionaries["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((entry, part) => entry?.[part], dict) ?? commonTranslation(key)
}
const rows = profiles.rows.map((row, i) => ({
  ...row,
  run: String(i) === running,
  running: false,
}))
const current = rows[Number(selected)]
const tab = ref(0)
export const AppModuleSetup = () => ({ tab, checkVersion() {} })
export const AppStore = () => {
  const store = baseStore()
  // ConfigManager's first-launch value differs from EditorConfig's fallback (auto).
  if (["consul", "rnacos", "qdrant", "nginx", "caddy"].includes(profiles.module)) store.editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
  return { ...store, config: { ...store.config, server: { [profiles.module ?? "apache"]: { current } } } }
}
export const BrewStore = () => ({
  module: () => ({ installed: rows, isService: false }),
  currentVersion: () => current,
})
export const ServiceActionStore = { pathSeting: {}, allPath: [], isInAppEnv: () => false }
export const Setup = () => ({
  fetching: ref(false),
  appStore: AppStore(),
  versions: ref(rows),
  versionRunning: computed(() => rows.some((row) => row.running)),
  editingNoteKey: ref(undefined),
  editingNoteValue: ref(""),
  noteKey: (row) => row.bin,
  getNote: () => "",
  isInEnv: (row) => profiles.path.includes(row.bin.slice(0, row.bin.lastIndexOf("/"))),
  isInAppEnv: () => false,
  currentVersion: ref(current),
})
export function AsyncComponentShow() { throw Error("Windows-only editor is outside this Unix capture") }
export default {}

export const AppServiceModule = {}
export const AsideSetup = () => ({
  showItem: ref(true), currentPage: ref("/" + (profiles.module ?? "apache")), serviceFetching: ref(false),
  serviceDisabled: computed(() => !rows.length), serviceDisabledTooltip: ref(""),
  serviceRunning: computed(() => rows.some(row => row.run)),
  nav() {}, groupDo() {}, switchChange() {}, stopNav() {},
})
