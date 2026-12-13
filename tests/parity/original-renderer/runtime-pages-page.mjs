import { getCurrentInstance, h } from "vue"
import PoperFix from "./src/render/core/directive/PoperFix"
import profile from "@proof/service-profiles"
import { AppStore } from "./common-adapters.mjs"
import Zig from "./src/render/components/Zig/Index.vue"
import Erlang from "./src/render/components/Erlang/Index.vue"
import DotNet from "./src/render/components/DotNet/Index.vue"
import Gradle from "./src/render/components/Gradle/Index.vue"
import Rust from "./src/render/components/Rust/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    AppStore().config.setup.theme = document.documentElement.className
    if (!profile.sdkmanMissing) window.Server.SdkmanHome = "/private/tmp/fixture/sdkman"
    window.populate(false)
    getCurrentInstance().appContext.app.use(PoperFix)
    return () => h(({ erlang: Erlang, zig: Zig, dotnet: DotNet, gradle: Gradle, rust: Rust })[profile.module])
  },
}
