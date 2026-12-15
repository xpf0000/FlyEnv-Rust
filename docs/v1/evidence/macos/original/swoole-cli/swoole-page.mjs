import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import Swoole from "./src/render/components/SwooleCli/Index.vue"

export default {
  setup() {
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(Swoole)
  },
}
