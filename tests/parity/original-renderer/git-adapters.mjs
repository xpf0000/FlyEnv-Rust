import { reactive } from "vue"
export { nativeTheme } from "./fixture-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}
export const clipboard = { writeText(text) { window.gitFixture.clipboard = text } }
const store = reactive({
  currentPage: "/git",
  config: { setup: { common: { showItem: {} }, theme: "light" } },
})
export const AppStore = () => store
export const BrewStore = () => ({ module: () => ({ installed: [] }) })
export const MessageError = message => { window.gitFixture.errors.push(message) }
const packs = import.meta.glob("./src/lang/{en,zh}/{base,nodejs,util}.json", { eager: true, import: "default" })
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? key
}

const q = new URLSearchParams(location.search)
const state = window.gitFixture = { available: q.get("available") === "true", hold: q.get("hold"),
  ops: [], commands: [], stops: [], errors: [] }
const channels = new Map()
const items = [
  ["Git Version", true, "git --version", "git version 2.49.0"],
  ["Git Path", true, "which git", "/opt/homebrew/bin/git"],
  ["SSH", true, "ssh -V", "OpenSSH_9.9p2, LibreSSL 3.3.6"],
  ["Git LFS", false, "git-lfs --version", "Command failed: \"git-lfs\" --version\n/bin/zsh:1: command not found: git-lfs"],
].map(([label, ok, value, message]) => ({ label, ok, value, message }))
let id = 0
export default {
  push() { throw Error("Unexpected side navigation") },
  off(key) { channels.delete(key) },
  on(key) {
    if (!key.startsWith("NodePty:data:")) throw Error(key)
    return { then(cb) { channels.set(key, cb) } }
  },
  sendSensitive(channel, key, data) {
    if (channel !== "NodePty:write") throw Error(channel)
    state.ops.push([channel, key, data])
    return { key: "write-" + ++id }
  },
  send(channel, arg, lines, oneFile, reportExitCode) {
    const key = "fixture-" + (++id)
    return { key, then(cb) {
      const reply = (data, code = 0) => queueMicrotask(() => cb(key, { code, data, msg: code ? "Fixture failure" : undefined }))
      state.ops.push([channel, arg])
      if (channel === "app-fork:git") {
        if (arg === "checkInstalled") {
          const deliver = () => reply({ installed: state.available, version: state.available ? items[0].message : "not found" })
          if (state.hold === "installed") state.ready = deliver
          else deliver()
          return
        }
        if (arg === "check") {
          const deliver = () => reply({ platform: "macOS", arch: "arm64", installed: true, items }, state.diagnosticsFailure ? 1 : 0)
          if (state.hold === "diagnostics") state.ready = deliver
          else deliver()
          return
        }
      }
      if (channel === "NodePty:init") return reply(key)
      if (channel === "NodePty:resize") return reply()
      if (channel === "NodePty:stop") { state.stops.push(arg); return reply() }
      if (channel === "NodePty:exec") {
        state.commands.push({ arg, lines, oneFile, reportExitCode })
        const stream = "NodePty:data:" + arg
        channels.get(stream)(stream, "$ " + lines.join(" && ") + "\r\n")
        state.finish = (code = 0) => {
          channels.get(stream)?.(stream, "Fixture complete\r\n")
          reply(undefined, code)
          delete state.finish
        }
        return
      }
      throw Error("Unsupported capture IPC " + channel)
    } }
  },
}
