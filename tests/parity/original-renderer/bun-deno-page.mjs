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
if (profile.projectEdit) {
  window.openForm = async (isEdit, edit) => {
    const { default: form } = await import("./src/render/components/LanguageProjects/ProjectEdit.vue")
    window.submitted = await AsyncComponentShow(form, { isEdit, edit, typeFlag: profile.module })
  }
}
const page = profile.module === "bun" ? Bun : Deno
export default profile.projectActions || profile.projectEdit ? {
  setup() {
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(page)
  },
} : page
