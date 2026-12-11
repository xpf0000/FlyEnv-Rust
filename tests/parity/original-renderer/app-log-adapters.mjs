import { I18nT as translated, fs as reader } from "./fixture-adapters.mjs"
export * from "./fixture-adapters.mjs"
export const I18nT = key => key === "aside.appLog" ? "App Log" : translated(key)
export const fs = { ...reader, writeFile: (name, value) => window.proofFiles.write(name, value) }
export const shell = { showItemInFolder: async name => { window.revealed = await window.proofFiles.reveal(name) } }
export const VueExtend = () => { throw Error("Unexpected component creation") }
export default { on: key => ({ then: listen => { window.deliver = value => listen(key, value) } }) }
