import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import RoadRunner from "./src/render/components/RoadRunner/Index.vue"

export default {
  setup() {
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(RoadRunner)
  },
}
