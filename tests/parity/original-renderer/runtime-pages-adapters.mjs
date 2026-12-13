import profile from "@proof/service-profiles"
import boundary, { BrewStore as shared, shell as recorder } from "./common-adapters.mjs"
import { ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export const shell = {
  async showItemInFolder(file) { recorder.showItemInFolder(file) },
  openExternal(url) { return recorder.openExternal(url) },
}
export default {
  push: (...args) => boundary.push(...args),
  inspect: (...args) => boundary.inspect(...args),
  remove: (...args) => boundary.remove(...args),
  ...(profile.module === "rust" ? rustIPC() : {}),
}
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}
export class ModuleStaticItem {}
export const installedVersionNoteKey = row => row.bin
export const setInstalledVersionNote = () => { throw Error("Read-only snapshot") }

const packs = import.meta.glob("./src/lang/{en,zh}/{nodejs,host,versionmanager,setup}.json", {
  eager: true, import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}
export const BrewStore = () => {
  const store = shared()
  const state = store.module(profile.module)
  if (!state.static) {
    Object.assign(state, {
      static: profile.static, sdkman: profile.sdkman, installedFetched: true,
      staticFetching: false, sdkmanFetching: false,
    })
  }
  return store
}
ServiceActionStore.isInEnv = row => profile.path.includes(row.bin.slice(0, row.bin.lastIndexOf("/")))
ServiceActionStore.isInAppEnv = row => row.bin === profile.rows[0].bin

// Keep RustupSetup and XTerm intact. These in-memory IPC replies never start a shell.
function rustIPC() {
  const state = window.rustFixture = { available: false, commands: [], stops: 0 }
  const channels = new Map()
  const bin = "/private/tmp/flyenv-projects/rust/bin/rustup"
  const toolchainList = profile.rows.map(({ path, version }, i) => ({
    path, version, isDefault: !i, name: i ? version : "stable",
  }))
  const targetList = [
    { name: "wasm32-unknown-unknown", installed: false },
    { name: "aarch64-apple-darwin", installed: true },
    { name: "x86_64-apple-darwin", installed: false },
  ]
  let id = 0
  const response = (data) => ({ code: 0, data })
  return {
    off(key) { channels.delete(key) },
    on(key) {
      if (!key.startsWith("NodePty:data:")) throw Error(key)
      return { then(cb) { channels.set(key, cb) } }
    },
    send(channel, arg, lines) {
      const key = "fixture-" + (++id)
      return { key, then(cb) {
        const reply = data => queueMicrotask(() => cb(key, response(data)))
        if (channel === "app-fork:rust") {
          if (arg === "checkRustup") return reply(state.available ? bin : "")
          if (arg === "rustupData") return reply({ toolchainList, targetList })
        }
        if (channel === "NodePty:init") return reply(key)
        if (channel === "NodePty:resize") return reply()
        if (channel === "NodePty:stop") {
          state.stops++
          return reply()
        }
        if (channel === "NodePty:exec") {
          const command = lines.find(line => line.startsWith("rustup "))
          if (!command) throw Error("Unexpected terminal command")
          state.commands.push(command)
          const stream = "NodePty:data:" + arg
          channels.get(stream)(stream, "$ " + command + "\r\n")
          state.finish = () => {
            channels.get(stream)(stream, "Fixture complete\r\n")
            delete state.finish
            reply()
          }
          return
        }
        throw Error("Unsupported capture IPC " + channel)
      } }
    },
  }
}
