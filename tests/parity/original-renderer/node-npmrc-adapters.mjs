import { I18nT as translate } from "./service-adapters.mjs"
export * from "./common-adapters.mjs"
export { AppModuleSetup } from "./src/render/core/Module"
export class ModuleCustomer {}

const packs = import.meta.glob("./src/lang/{en,zh}/{host,base,conf,nodejs}.json", {
  eager: true,
  import: "default",
})
export function I18nT(key) {
  const [group, ...parts] = key.split(".")
  const pack = packs["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return parts.reduce((value, part) => value?.[part], pack) ?? translate(key)
}

const home = "/private/tmp/flyenv-node-fixture"
const config = home + "/.npmrc"
const backup = home + "/export.conf"
const load = home + "/source.conf"
const record = window.record = { reads: [], saved: [], choices: [], revealed: [] }
const fixture = window.fixture = {
  exists: true,
  raw: [
    "# Private fixture",
    "registry=https://registry.npmjs.org/",
    "disturl=https://registry.npmjs.org/-/binary/node/",
    "sass_binary_site=https://registry.yarnpkg.com/node-sass",
    "# phantomjs_cdnurl=https://r.cnpmjs.org/phantomjs",
    "chromedriver_cdnurl=https://r.cnpmjs.org/-/binary/chromedriver/",
    "electron_mirror=https://registry.npmjs.org/-/binary/electron/",
    "audit=false",
    "",
  ].join("\n"),
  imported: "registry=https://registry.yarnpkg.com/\naudit=true\n",
}
export const BrewStore = () => ({
  module: () => ({ installed: [] }),
  currentVersion: () => undefined,
})
export const fs = {
  async existsSync(file) {
    if (file !== config) throw Error(file)
    return fixture.exists
  },
  async readFile(file) {
    record.reads.push(file)
    if (file === config && fixture.exists) return fixture.raw
    if (file === load) return fixture.imported
    throw Error(file)
  },
  async stat(file) {
    if (file !== load) throw Error(file)
    return { size: fixture.imported.length }
  },
  async writeFile(file, value) {
    if (file === config && fixture.exists) fixture.raw = value
    else if (file !== backup) throw Error(file)
    record.saved.push([file, value])
  },
}
export const dialog = {
  async showOpenDialog(options) {
    record.choices.push(options)
    return { canceled: false, filePaths: [load] }
  },
  async showSaveDialog(options) {
    record.choices.push(options)
    return { canceled: false, filePath: backup }
  },
}
export const shell = {
  async showItemInFolder(file) {
    if (file !== config) throw Error(file)
    record.revealed.push(file)
  },
}
export default { off() {}, send(channel) { throw Error(channel) } }
