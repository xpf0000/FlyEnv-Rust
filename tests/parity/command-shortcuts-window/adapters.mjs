import { reactive } from "vue"
const lang = new URLSearchParams(location.search).get("lang")
export const AppI18n = () => ({ global: { locale: lang } })
export const AsideSetup = () => ({ showItem: true, currentPage: "/command-shortcuts", nav() {} })
export function reactiveBind(instance) {
  const obj = reactive(instance)
  for (const key of Object.getOwnPropertyNames(Object.getPrototypeOf(obj))) {
    if (key !== "constructor" && typeof obj[key] === "function") obj[key] = obj[key].bind(obj)
  }
  return obj
}
// Only the storage adapter persists data, in the current renderer's memory.
const probe = (window.probe = { errors: [], reads: 0, writes: 0, failedWrites: 0 })
window.addEventListener("error", (e) => probe.errors.push(e.message))
window.addEventListener("unhandledrejection", (e) => probe.errors.push(String(e.reason)))
const rejected = () => {
  probe.errors.push("Unexpected host interaction")
  throw Error("No system access")
}
export const shell = { openPath: rejected }
export const dialog = { showOpenDialog: rejected }
export const forkTerminalRequest = rejected
const storageKey = "flyenv-plugin-command-shortcuts-v1"
export const StorageGetAsync = async (key) => {
  if (key !== storageKey) rejected()
  if (++probe.reads === 1) return { version: 2, folders: [] }
  if (!probe.catalog) throw Error("no found")
  return structuredClone(probe.catalog)
}
export const StorageSetAsync = async (key, value) => {
  if (key !== storageKey) rejected()
  if (probe.fail) {
    probe.failedWrites++
    throw Error("Fixture write failed")
  }
  probe.writes++
  probe.catalog = structuredClone(value)
}
let id = 0
crypto.randomUUID = () => "00000000-0000-4000-8000-" + String(++id).padStart(12, "0")
