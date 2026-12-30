import profile from "@proof/service-profiles"
import { reactive } from "vue"
import boundary, { AppStore as sharedApp, BrewStore as shared, shell as recorder } from "./common-adapters.mjs"
import { ServiceActionStore, I18nT as translate } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export const AppStore = () => profile.sdkmanMissing ? reactive(sharedApp()) : sharedApp()
export const shell = {
  async showItemInFolder(file) { recorder.showItemInFolder(file) },
  openExternal(url) { return recorder.openExternal(url) },
}
export default {
  push: (...args) => boundary.push(...args),
  inspect: (...args) => boundary.inspect(...args),
  remove: (...args) => boundary.remove(...args),
  ...profile.ipc,
  ...(profile.module === "rust" || profile.sdkmanMissing ? terminalIPC() : {}),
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
      static: profile.static, sdkman: profile.sdkmanMissing ? [] : profile.sdkman, installedFetched: true,
      staticFetching: false, sdkmanFetching: false,
    })
    if (profile.sdkmanMissing) state.fetchSdkman = () => {
      if (!window.Server.SdkmanHome) throw Error("SDKMAN queried before detection")
      window.sdkmanFixture.fetches++
      state.sdkman = [...profile.sdkman]
    }
  }
  return store
}
ServiceActionStore.isInEnv = row => profile.path.includes(row.bin.slice(0, row.bin.lastIndexOf("/")))
ServiceActionStore.isInAppEnv = row => row.bin === (profile.managedBin ?? profile.rows[0].bin)

// Keep RustupSetup, SdkmanSetup and XTerm intact. These replies never start a shell.
function terminalIPC() {
  const state = { available: false, commands: [], stops: 0 }
  if (profile.sdkmanMissing) {
    window.sdkmanFixture = state
    state.checks = state.fetches = 0
    state.broadcast = () => {
      window.Server.SdkmanHome = "/private/tmp/fixture/sdkman"
      AppStore().envIndex++
    }
  } else window.rustFixture = state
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
    send(channel, arg, lines, oneFile, reportExitCode) {
      const key = "fixture-" + (++id)
      return { key, then(cb) {
        const reply = data => queueMicrotask(() => cb(key, response(data)))
        if (profile.sdkmanMissing && channel === "app-check-brewport") {
          state.checks++
          return reply(true)
        }
        if (!profile.sdkmanMissing && channel === "app-fork:rust") {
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
          const command = profile.sdkmanMissing ? lines.join(" && ") : lines.find(line => line.startsWith("rustup "))
          if (!command) throw Error("Unexpected terminal command")
          state.commands.push(profile.sdkmanMissing ? { lines, oneFile, reportExitCode } : command)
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
