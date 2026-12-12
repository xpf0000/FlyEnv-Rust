import { reactive } from "vue"
export { I18nT } from "./settings-adapters.mjs"

// First-run setup defaults from src/main/core/ConfigManager.ts, prior to INIT_CONFIG.
const setup = reactive({ theme: new URLSearchParams(location.search).get("theme"),
  editorConfig: { theme: "vs-dark", fontSize: 16, lineHeight: 2 } })
export const saved = []
export const AppStore = () => ({
  config: { setup },
  editorConfig: setup.editorConfig,
  saveConfig: async () => saved.push(JSON.parse(JSON.stringify(setup))),
})
export const SetupStore = () => ({ tab: "editor" })
export const nativeTheme = { shouldUseDarkColors: async () => setup.theme === "dark", on() {}, removeListener() {} }
