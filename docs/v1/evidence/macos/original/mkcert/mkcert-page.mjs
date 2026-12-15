import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import MkCert from "./src/render/components/MkCert/Index.vue"

export default {
  setup() {
    getCurrentInstance().appContext.app.config.errorHandler = error => { window.failure = error.stack || String(error) }
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(MkCert)
  },
}
