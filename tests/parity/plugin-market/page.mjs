import { h } from "vue"
import Setup from "./src/render/components/Setup/Index.vue"
import { SetupStore } from "./src/render/components/Setup/store"
import { PluginMarket } from "./src/render/components/Setup/Plugins/controller"

export default {
  setup() {
    const store = SetupStore()
    store.tab = "plugins"
    window.market = PluginMarket
    window.settings = store
    return () => h(Setup)
  },
}
