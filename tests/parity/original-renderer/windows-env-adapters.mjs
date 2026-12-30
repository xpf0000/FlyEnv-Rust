// The original Tools, SystenEnv/setup, Windows page and edit dialog run.
// Only test directory metadata is ever available. No IPC or registry writes.
import { createApp, ref } from "vue"
import ElementPlus from "element-plus"
import "./src/render/components/YbBaseDialog/index.vue?vue&type=style&index=0&lang.css"
import env from "./src/render/components/Tools/SystenEnv/Module.ts"
import { I18nT } from "./fixture-adapters.mjs"
export const AppToolModules = [env]
const blocked = () => { throw Error("Not available in this read-only capture") }
export const MessageSuccess = blocked, MessageError = blocked, uuid = blocked
export const fs = {existsSync:blocked}, clipboard={writeText:blocked}, shell={openPath:blocked}, exec={exec:blocked}
export const chooseFolder=blocked, isAbsolute=blocked
export function ArrayMoveItem(items, from, to) {
  const moved=items.slice()
  moved.splice(to,0,moved.splice(from,1)[0])
  return moved
}
let close
export function AsyncComponentSetup() {
  return {show:ref(false), callback:blocked, closedFn:()=>close(), onClosed(){}, onSubmit(){}}
}
export function AsyncComponentShow(type,props) {
  const element=document.body.appendChild(document.createElement("div"))
  const app=createApp(type,props)
  app.use(ElementPlus)
  app.config.globalProperties.$t=I18nT
  const dialog=app.mount(element)
  close=()=>{app.unmount();element.remove()}
  dialog.show=true
  return new Promise(()=>{})
}
const list=[
  {path:"%SystemRoot%\\system32",raw:"C:\\Windows\\system32",error:false},
  {path:"C:\\FlyEnv\\bin",raw:"C:\\FlyEnv\\bin",error:false},
  {path:"%MISSING%",raw:"%MISSING%",error:true},
]
export default {
  off(){},
  send(channel,fn) {
    if (channel!=="app-fork:tools" || fn!=="envPathList") blocked()
    return {then(done){queueMicrotask(()=>done("read",{code:0,data:{rawPath:list.map(i=>i.path).join(";"),list}}))}}
  }
}
