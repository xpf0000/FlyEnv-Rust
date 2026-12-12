import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import Ruby from "./src/render/components/Ruby/Index.vue"
import Perl from "./src/render/components/Perl/Index.vue"
import profile from "@proof/service-profiles"

export default {
  setup() {
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(profile.module === "ruby" ? Ruby : Perl)
  },
}
