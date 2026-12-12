import Bun from "./src/render/components/Bun/Index.vue"
import Deno from "./src/render/components/Deno/Index.vue"
import profile from "@proof/service-profiles"
export default profile.module === "bun" ? Bun : Deno
