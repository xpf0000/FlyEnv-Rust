import { createApp, h, ref } from "vue"
import ElementPlus from "element-plus"
import "element-plus/dist/index.css"
import "./src/render/index.scss"
import "./src/render/style/index.scss"
import "./src/render/style/light.scss"
import Editor from "./src/render/components/StartupGroup/GroupEditor.vue"
import Icon from "./src/render/components/VueSvgIcon/use.vue"
import Symbols from "./src/render/components/VueSvgIcon/svg.vue"
import { group } from "./startup-adapters.mjs"
document.documentElement.lang = "en"
window.Server = {isWindows:false,isMacOS:true}
const visible = ref(true)
const app=createApp({render:()=>h("div",[h(Symbols),h(Editor,{
  modelValue:visible.value,group,"onUpdate:modelValue":value=>visible.value=value,
})])})
app.use(ElementPlus)
app.component("YbIcon",Icon)
app.mount("#app")
