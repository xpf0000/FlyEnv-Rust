import { reactive } from "vue"
import fixture from "./host-rows.json"
export const rows = new URLSearchParams(location.search).has("edit") ? fixture.before : fixture.saved
const dictionaries = import.meta.glob("./src/lang/en/{base,host,common}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...segments] = key.split(".")
  return segments.reduce((dict, part) => dict?.[part], dictionaries["./src/lang/en/" + group + ".json"]) ?? key
}
const store = reactive({ hosts: rows, config: { setup: { common: { showItem: { apache: true, nginx: true } }, hosts: {} } } })
export const AppStore = () => store
export const BrewStore = () => ({ module: name => ({ installed: ["nginx", "apache"].includes(name) ? [{run:true}] : [] }) })
export const SetupStore = () => ({ isActive: false })
export const HostStore = { tab: "php", index: 1, tabList: () => rows }
export const ensureDataDirectoryReady = async () => false
function unavailable() { throw Error("Operation outside the read-only Host capture") }
export const VueExtend = unavailable
export const handleHost = unavailable, MessageError = unavailable, MessageSuccess = unavailable
export const uuid = () => "private-fixture"
export default {}
