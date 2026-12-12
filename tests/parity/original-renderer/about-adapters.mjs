import release from "./package.json"
export { I18nT } from "./settings-adapters.mjs"

const unavailable = () => { throw Error("Unavailable in the isolated About view") }
export const SetupStore = () => ({ tab: "about" })
export const AppStore = () => ({ checkUpdate: unavailable })
export const app = { getVersion: async () => release.version }
export const shell = { openExternal: unavailable }
export const AsyncComponentShow = unavailable
export default { send: unavailable, off: unavailable }
