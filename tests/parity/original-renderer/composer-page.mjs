import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import PHP from "./src/render/components/PHP/Index.vue"
import Java from "./src/render/components/Java/Index.vue"
import profile from "@proof/service-profiles"

export default {
  setup() {
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(profile.module === "composer" ? PHP : Java)
  },
}
