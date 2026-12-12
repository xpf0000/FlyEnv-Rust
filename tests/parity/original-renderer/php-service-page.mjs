import { setupRows } from "./bun-deno-adapters.mjs"
import { getCurrentInstance, h, ref } from "vue"
import { AppStore } from "./common-adapters.mjs"
import { AppModuleTab } from "./src/render/core/Module"
import PoperFix from "./src/render/core/directive/PoperFix"
import PHP from "./src/render/components/PHP/Index.vue"
import FPM from "./src/render/components/PHPFPM/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    AppStore().config.setup.theme = document.documentElement.className
    AppStore().editorConfig.init({ theme: "vs-dark", fontSize: 16, lineHeight: 2 })
    window.Server.PhpDir = "/private/tmp/flyenv-php/data/php"
    setupRows()
    getCurrentInstance().appContext.app.use(PoperFix)
    const fpm = ref(false)
    window.tabs = AppModuleTab
    window.showFpm = (value) => {
      fpm.value = value
    }
    return () => h(fpm.value ? FPM : PHP)
  },
}
