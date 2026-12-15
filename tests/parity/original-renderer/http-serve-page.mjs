import { h, getCurrentInstance, ref } from "vue"
import { I18nT } from "./bun-deno-adapters.mjs"
import Base from "./src/render/core/Base"
import HttpServe from "./src/render/components/HttpServe/Index.vue"

export default {
  setup() {
    const query = new URLSearchParams(location.search)
    document.documentElement.lang = query.get("lang")
    document.documentElement.className = query.get("theme")
    const app = getCurrentInstance().appContext.app
    app.config.globalProperties.$t = I18nT
    Base.init(app)
    const visible = ref(true)
    window.httpProbe.setVisible = (value) => { visible.value = value }
    window.httpProbe.setMounted()
    return () => visible.value ? h(HttpServe) : null
  },
}
