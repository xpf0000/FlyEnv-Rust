import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import Flutter from "./src/render/components/Flutter/Index.vue"

export default {
  setup() {
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(Flutter)
  },
}
