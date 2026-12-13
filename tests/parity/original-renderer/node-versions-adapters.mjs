import { I18nT as translate } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}

const packs = import.meta.glob("./src/lang/{en,zh}/{host,base,common,nodejs,util}.json", {
  eager: true, import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}

const record = window.record = {
  tools: [], paths: [], scans: 0, requests: [], commands: [], closed: [], stops: [],
}
const fixture = window.fixture = {
  remote: ["25.8.0", "24.14.0", "22.14.0", "20.18.1", "18.20.8", "16.20.2", "14.21.3", "8.17.0"],
  installed: { fnm: false, nvm: false },
  local: {
    default: { versions: ["24.14.0","22.14.0"], current: "24.14.0" },
    fnm: { versions: ["22.14.0","20.18.1"], current: "22.14.0" },
    nvm: { versions: ["18.20.8","16.20.2"], current: "16.20.2" },
  },
}
const node = { installedFetched: true, async fetchInstalled() { record.scans++ } }
export const BrewStore = () => ({ module: () => node })
export const ServiceActionStore = {
  async updatePath(item, key) {
    record.paths.push([key, item])
    fixture.local.default.current = item.path.split("/v").at(-1)
  },
}
const listeners = new Map()
let seq = 0
export default {
  on(key) { return { then(handler) { listeners.set(key, handler) } } },
  off(key) { listeners.delete(key); record.closed.push(key) },
  sendSensitive() { return {key: "input"} },
  send(channel, ...args) {
    const key = channel + "-" + ++seq
    return { key, then(handler) {
      const ok = data => handler(key, { code: 0, data })
      if (channel === "app-fork:node") {
        record.requests.push(args)
        const [action, tool] = args
        if (action === "allVersion") return ok({ all: fixture.remote })
        if (action === "checkInstalled") return ok({ installed: fixture.installed[tool] })
        if (action === "localVersion") return ok(fixture.local[tool])
        if (action === "installOrUninstall") {
          handler(key, { code: 200, msg: { progress: 37 } })
          window.complete = data => handler(key, data)
          return
        }
      }
      if (channel === "NodePty:init") return ok(key)
      if (channel === "NodePty:resize") return ok()
      if (channel === "NodePty:stop") {
        record.stops.push(args[0])
        return ok()
      }
      if (channel === "NodePty:exec") {
        record.commands.push(args)
        const stream = "NodePty:data:" + args[0]
        const emit = value => listeners.get(stream)(stream, value)
        emit(args[1].at(-1) + "\r\n")
        handler(key, {code: 200})
        window.finish = () => {
          emit("Done\r\n")
          ok()
        }
        return
      }
      throw Error(channel + " " + JSON.stringify(args))
    } }
  },
}
