import { h, getCurrentInstance } from "vue"
import { AppStore } from "./bun-deno-adapters.mjs"
import PoperFix from "./src/render/core/directive/PoperFix"
import kimi from "./src/render/components/Kimi/Index.vue"
import claudeCode from "./src/render/components/ClaudeCode/Index.vue"
import codex from "./src/render/components/Codex/Index.vue"
import openCode from "./src/render/components/OpenCode/Index.vue"
import antigravity from "./src/render/components/Antigravity/Index.vue"
import copilotCli from "./src/render/components/CopilotCli/Index.vue"
export default {
  setup() {
    const query = new URLSearchParams(location.search)
    window.Server.Lang = query.get("lang")
    AppStore().config.setup.theme = query.get("theme")
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h({kimi,claudeCode,codex,openCode,antigravity,copilotCli}[query.get("module")])
  },
}
