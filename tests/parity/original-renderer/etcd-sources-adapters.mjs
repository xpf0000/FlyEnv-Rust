// Static releases observed on macOS arm64 in the native Etcd window.
// The original component, list setup, row model and delete dialog run unmodified.
import { createApp, reactive, ref } from "vue"
import ElementPlus from "element-plus"
import { ModuleStaticItem } from "./src/render/core/Module/ModuleStaticItem"

const releases = ["3.6.17", "3.7.4", "3.5.36"].map(version => {
  const name = "etcd-" + version
  const appDir = "/private/tmp/flyenv-etcd-static-window-exg36riq/app/etcd/packages/" + name
  return new ModuleStaticItem({ name, version, typeFlag: "etcd", appDir, bin: appDir + "/etcd",
    url: "https://github.com/etcd-io/etcd/releases/download/v" + version + "/etcd-v" + version + "-darwin-arm64.zip" })
})
const state = reactive({
  static: [...releases], staticFetching: false,
  fetchStatic() { this.static = [...releases] },
  async fetchInstalled() { return releases.filter(row => row.installed) },
})
export const BrewStore = () => ({ LibUse: {}, module: () => state })
export const AppModuleSetup = () => ({ tab: ref(1), checkVersion() {} })
export const BrewSetup = {}, SdkmanSetup = {}, MacPortsSetup = {}, homebrewUpgrade = {}
export const VueExtend = (component, data) => createApp(component, data).use(ElementPlus)
let note = ""
window.showInstalled = (remark = "") => {
  note = remark
  state.static.find(row => row.version === "3.7.4").installed = true
}
export const installedVersionNote = () => note
export default {
  inspect: async target => {
    if (target.bin !== releases[1].bin) throw Error("Unexpected deletion target")
    return { path: target.path }
  },
  isDeleting: () => false,
  remove: () => { throw Error("Read-only Etcd capture") },
}
