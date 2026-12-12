import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import Bun from "./src/render/components/Bun/Index.vue"
import Deno from "./src/render/components/Deno/Index.vue"
import profile from "@proof/service-profiles"
import LogViewer from "./src/render/components/LanguageProjects/LogViewer.vue"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent"

if (profile.log) {
  const item = profile.projects.find(row => row.id === profile.log.id)
  window.showProjectLog = () => { AsyncComponentShow(LogViewer, { item }) }
}
const page = profile.module === "bun" ? Bun : Deno
export default profile.projectActions ? {
  setup() {
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(page)
  },
} : page
