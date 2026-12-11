import { computed, ref } from "vue"
import savedRows from "./minio-rows.json"
import { AppStore as baseStore, I18nT as commonTranslation, shell as baseShell } from "./fixture-adapters.mjs"
export * from "./fixture-adapters.mjs"

const dictionaries = import.meta.glob("./src/lang/en/{service,util}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  return parts.reduce((value, part) => value?.[part], dictionaries[`./src/lang/en/${group}.json`]) ?? commonTranslation(key)
}

const stopped = new URLSearchParams(location.search).get("state") === "stopped"
const rows = savedRows.map((row, i) => ({...row, run: !stopped && i === 1}))
const current = rows[1]
export const MinioSetup = {dir: {[current.bin]: "/visual-fixture/minio/volumes/release 0"}, save() {}}
export const shell = {...baseShell, async openExternal(url) { window.minioCaptureUrl = url }}
export const chooseFolder = () => Promise.reject(new Error("Read-only fixture"))
export const AppModuleSetup = () => ({tab: ref(0), checkVersion() {}})
export const AppStore = () => {
  const store = baseStore()
  return {...store, config: {...store.config, server: {minio: {current}}}}
}
export const BrewStore = () => ({module: () => ({installed: rows, isService: true}), currentVersion: () => current})
export const ServiceActionStore = {pathSeting: {}, allPath: [], isInAppEnv: () => false}
export const Setup = () => ({
  fetching: ref(false), appStore: AppStore(), versions: ref(rows), versionRunning: computed(() => rows.some(r => r.run)),
  currentVersion: ref(current), editingNoteKey: ref(), editingNoteValue: ref(""),
  noteKey: row => row.bin, getNote: () => "", isInEnv: () => false, isInAppEnv: () => false,
})
export default {}
