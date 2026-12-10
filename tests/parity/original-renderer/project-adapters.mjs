import { reactive } from "vue"
import states from "./project-rows.json"
export { I18nT, AppStore, SetupStore, MessageError, AsyncComponentShow, default } from "./settings-adapters.mjs"

const rows = states[new URLSearchParams(location.search).get("size")]
const store = reactive({ search: "", fetching: false, project: rows.map(row => ({ ...row, state: { running: false, isRun: false } })) })
export const ProjectSetup = () => store
export const BrewStore = () => ({ module: () => ({ installed: rows.filter(r => r.binBin).map(r => ({ bin: r.binBin, path: r.binPath, version: r.binVersion })) }) })
export const Project = {}, shell = {}, ProjectItem = {}
