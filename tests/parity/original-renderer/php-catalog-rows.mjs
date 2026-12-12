// Appended to the PHP service adapter. The Vue source selection and controllers are real.
import { HomebrewUpgradeController } from "./src/render/components/VersionManager/brew/UpgradeController"

export function I18nT(key, values = {}) {
  return serviceText(key).replace(/\{(\w+)\}/g, (s, name) => values[name] ?? s)
}

const tap = "shivammathur/php/php@8.4"
const brew = [
  { name: "php", version: "8.5.12", installed: true },
  { name: "php@8.4", version: "8.4.23", installed: false },
  { name: tap, version: "8.4.23", installed: true },
]
const port = [
  { name: "php56", version: "5.6.40", installed: false },
  { name: "php84", version: "8.4.23", installed: true },
  { name: "php83", version: "8.3.32", installed: false },
]
record.fetches = []
Object.assign(data, {
  brew: [...brew], port: [...port],
  async fetchBrew() { record.fetches.push("brew"); this.brew = [...brew]; return true },
  async fetchPort() { record.fetches.push("port"); this.port = [...port] },
})
record.queries = []
export const homebrewUpgrade = reactive(new HomebrewUpgradeController({
  async call(method, [names]) {
    if (method !== "getUpgradeCatalog") throw Error("Read-only catalog fixture")
    record.queries.push([...names])
    const rows = names.map(name => ({
      formula: name === "php" ? "homebrew/core/php" : name,
      installedVersions: name === "php" ? ["8.4.1","8.4.2"] : ["8.4.22"],
      availableVersion: name === "php" ? "8.5.12" : "8.4.23",
      reason: name === tap ? "pinned" : undefined,
      eligible: name === "php", pinned: name === tap, outdated: true,
    }))
    return { rows, failures: [] }
  },
}))

// A manual refresh clears the preloaded list and reaches phpBrewInitiated.
// Delay only the tap callback. Verify that the normal list renders before it.
record.tap = []
record.saved = []
AppStore().saveConfig = async () => { record.saved.push(AppStore().config.setup.phpBrewInitiated) }
export default {
  ...serviceBoundary,
  send(channel, method, name) {
    if (channel !== "app-fork:brew") return serviceBoundary.send(channel, method, name)
    if (method !== "addTap" || name !== "shivammathur/php") throw Error("Unexpected tap")
    record.tap.push(name)
    return {then(done) { window.finishTap = () => done("memory", {code:0, data:2}) }}
  },
}
