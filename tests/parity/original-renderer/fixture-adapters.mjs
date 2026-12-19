import editorConfig from "./src/render/store/module/EditorConfig"

const dictionaries = import.meta.glob(
  "./src/lang/{en,zh}/{base,nginx,redis,mysql,apache,common,menu,conf,tools,toolType,util}.json",
  {
    eager: true,
    import: "default",
  },
)
export function I18nT(key) {
  const [group, ...segments] = key.split(".")
  const dictionary =
    dictionaries["./src/lang/" + document.documentElement.lang + "/" + group + ".json"]
  return segments.reduce((value, segment) => value?.[segment], dictionary) ?? key
}

// These views consume an editor preference and a stopped service. All system actions
// outside the measured states fail closed. File contents come from the isolated host.
export const AppStore = () => ({
  editorConfig,
  config: { setup: { theme: document.documentElement.className },
    server: { redis: { current: { version: new URLSearchParams(location.search).get("major") } } } },
})
export const BrewStore = () => ({
  module: () => ({ installed: [], isService: false }),
  currentVersion: () => undefined,
})
function unavailable() {
  throw Error("Operation outside this read-only component capture")
}
export const fs = {
  existsSync: (file) => window.proofFiles.exists(file),
  readFile: (file) => window.proofFiles.read(file),
  writeFile: unavailable,
  stat: unavailable,
}
export const dialog = { showOpenDialog: unavailable, showSaveDialog: unavailable }
export const shell = { showItemInFolder: unavailable, openExternal: unavailable }
export const clipboard = { writeText: unavailable }
export const nativeTheme = {
  shouldUseDarkColors: async () => document.documentElement.classList.contains("dark"),
}
export class FileWatcher {
  constructor(file, callback) {
    this.close = window.proofFiles.watch(file, callback)
  }
}
export const versionFixed = unavailable,
  staticVersionDel = unavailable
export default { send: unavailable, off: unavailable }
