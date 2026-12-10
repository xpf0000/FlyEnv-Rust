import { StartupGroup } from "./src/render/components/StartupGroup/class/StartupGroup.ts"
import { StartupGroupCandidate } from "./src/render/components/StartupGroup/class/StartupGroupCandidate.ts"
import fixture from "./startup-fixture.json"
export { I18nT } from "./settings-adapters.mjs"
export const MessageWarning = message => { throw Error(message) }
export const AppModuleTypeList = ["dataBaseServer"]
export const group = fixture.groups[0]
const versions = fixture.versions
const names = { mongodb: "MongoDB", redis: "Redis" }
const rows = group.items.map(item => ({
  key: StartupGroup.itemKey(item), label: names[item.module] + " " + versions[item.module],
  moduleLabel: names[item.module], moduleType: "dataBaseServer", displayName: versions[item.module],
  displayPath: item.versionPath, item,
}))
export const StartupGroupManager = {
  runtime: {listCandidates: async () => rows},
  candidate: new StartupGroupCandidate(() => crypto.randomUUID()),
  store: {update: async (id,draft) => { window.savedGroup = {id,...draft} }},
}
