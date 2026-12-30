// Read-only fixture boundary. The original Tool page, PortKill view, CSS,
// dictionaries and confirm component run unchanged. No real IPC or signals.
import { createApp, reactive, ref } from "vue"
import "./src/render/components/YbBaseDialog/index.vue?vue&type=style&index=0&lang.css"
import Dialog from "./src/render/components/XTermExecDialog/index.vue"
import ElementPlus, { ElMessageBox } from "element-plus"
import port from "./src/render/components/Tools/PortKill/Module.ts"
import { I18nT } from "./fixture-adapters.mjs"
export const AppToolModules = [port]
const forbidden = () => { throw Error("No external operations in the port capture") }
export const AsyncComponentShow = forbidden, MessageSuccess = forbidden, uuid = forbidden
export const SearchHistory = { init() {}, add() {}, search: {port: ["8133", "81"]} }
const processes = [
 {PID:"5011",PPID:"1",USER:"fly",COMMAND:"/usr/local/bin/web --port 8133"},
 {PID:"5012",PPID:"5011",USER:"fly",COMMAND:"web worker"},
 {PID:"5020",PPID:"1",USER:"fly",COMMAND:"sidecar"},
]
export function AsyncComponentSetup() {
  return {show:ref(false), callback(){}, closedFn(){}, onClosed(){}, onSubmit(){}}
}

function showTerminal() {
  const container=document.body.appendChild(document.createElement("div"))
  const item=reactive({
    execing:true, execEnd:false, mount(){}, unmount(){}, taskCancel(){}, taskConfirm(){},
  })
  const app=createApp(Dialog,{title:I18nT("util.toolPortKill"),item,exitOnClose:true})
  app.use(ElementPlus)
  const dialog=app.mount(container)
  dialog.show=true
  window.finishTerminal=()=>{item.execEnd=true}
}
const tool = reactive({
  lastPort: "", rows: [], processes: [], killing:false, querying:false,
  kill(pids, sudo) {
    if (!sudo || window.Server.isWindows || pids.join(",") !== "5011,5012") forbidden()
    showTerminal()
  },
  search(port) {
    this.lastPort=port
    this.processes=port?processes:[]
    this.rows=port?[{...processes[0],children:[processes[1]]},processes[2]]:[]
  },
  _Confirm(content,title=I18nT("base.delAlertTitle"),options) {
    return ElMessageBox.confirm(content,title,{confirmButtonText:I18nT("base.confirm"),
      cancelButtonText:I18nT("base.cancel"),closeOnClickModal:false,type:"warning",...options})
  },
})
export default tool
