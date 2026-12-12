import Bun from "./src/render/components/Bun/Index.vue"
import Deno from "./src/render/components/Deno/Index.vue"
import profile from "@proof/service-profiles"
import LogViewer from "./src/render/components/LanguageProjects/LogViewer.vue"
import { AsyncComponentShow } from "./src/render/util/AsyncComponent"

if (profile.log) {
  const item = profile.projects.find(row => row.id === profile.log.id)
  window.showProjectLog = () => { AsyncComponentShow(LogViewer, { item }) }
}
export default profile.module === "bun" ? Bun : Deno
