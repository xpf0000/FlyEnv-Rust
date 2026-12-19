const state = window.referenceTools = { clipboard: [], links: [], reads: [], writes: [], mimeRequests: 0, mimeLoads: 0 }
const unavailable = () => { throw Error("Operation outside the reference tools capture") }

// The immutable MIME snapshot is the exact output of the pinned original's
// installed mime-types package. Keep the data in a lazy chunk, as in the source.
let mimePromise
export const mime = {
  async types() {
    state.mimeRequests++
    if (new URLSearchParams(location.search).has("mimeFailure")) return { types: {}, extensions: {} }
    if (!mimePromise) {
      state.mimeLoads++
      mimePromise = import("./reference-mime-data.json").then(({ default: maps }) => maps)
    }
    return mimePromise
  },
}
export const clipboard = { writeText(value) { state.clipboard.push(value) } }
export const shell = { openExternal(url) { state.links.push(url) } }

let toolData = JSON.stringify({ like: [], custom: [] })
function checkToolPath(name) {
  if (name !== "/reference-tools/app.tools.json") throw Error("Unexpected tools path: " + name)
}
export const fs = {
  async existsSync(name) { checkToolPath(name); return true },
  async readFile(name) { checkToolPath(name); state.reads.push(name); return toolData },
  async writeFile(name, value) { checkToolPath(name); state.writes.push(value); toolData = value },
}
export const AsyncComponentShow = unavailable, AsyncComponentSetup = unavailable, uuid = unavailable
export default { _Confirm: unavailable }
