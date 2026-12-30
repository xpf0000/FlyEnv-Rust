// Original renderer comparison with the same synthetic process tree. Both
// fixtures keep IPC, signals and the PTY outside the rendered components.
import { mount, signal, Text, View, windowSize } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import type { TerminalBatch } from "../../src/bridge"
import { locale } from "../../src/lang"
import { createToolsModule } from "../../src/modules/Tools/Module"
import { createPortController } from "../../src/modules/Tools/PortKill/Controller"
import { portDefinition } from "../../src/modules/Tools/PortKill/Index"
import { createSudoKill } from "../../src/modules/Tools/PortKill/Sudo"
import { applyAppearance } from "../../src/theme"

function Probe() {
  const rows = [
    {pid:5011,ppid:1,user:"fly",command:"/usr/local/bin/web --port 8133"},
    {pid:5012,ppid:5011,user:"fly",command:"web worker"},
    {pid:5020,ppid:1,user:"fly",command:"sidecar"},
  ]
  const os = signal("")
  const events = signal("")
  const mark = (text:string) => events.update(before => before + text)
  let opened = 0, started = 0, closed = 0
  const batch = (done:boolean):TerminalBatch => ({
    data:"",next:1,more:false,truncated:false,error:null,code:done ? 0 : null,
    signal:null,canceled:false,finished:done,
  })
  const sudo = createSudoKill({
    open: async stop => {
      mark(stop.pids.join(",") + " ")
      started = Date.now()
      return {id:++opened,pid:42,resumed:false}
    },
    channel:{
      read:async()=>batch(opened === 2 && Date.now()-started>1650),
      close:async()=>{ closed++; return batch(true) },
      write:async()=>{},resize:async()=>{},
    },
    warn:()=>mark("warning "),
  })
  const owner = createPortController({
    history:async()=>["8133","81"],
    query:async port=>({id:1,rows:port==="8133" ? rows : []}),
    stop:async(stop,elevated)=>{
      if (!stop.confirmed || stop.id !== 1) throw Error("unexpected snapshot")
      if (elevated) return sudo.run(stop)
      mark(stop.pids.join(",") + " ")
      return true
    },
    empty:()=>mark("empty "),
    success:()=>mark("ok " + closed),
    error:()=>mark("error " + closed + " "),
  })
  const choose = (system:string) => {
    const dark = windowSize().width === 800
    applyAppearance(dark ? "dark" : "light", dark ? "#409eff" : "#1573e6")
    locale.set(dark ? "zh-CN" : "en")
    os.set(system)
  }
  function Toolbox() {
    const tools = createToolsModule({port: portDefinition(owner, sudo, os() === "windows")})
    return tools.page!()
  }
  // Match Tools' parent Main and the real sidebar widths. The toolbar, tree,
  // title, search, card insets and dialogs all come from the production module.
  return <View class="flex-1 bg-background py-5 pr-[22px]"
    style={{paddingLeft:14 + (windowSize().width===800 ? 45 : 280)}}>
    <If when={!os()}>
      <Each of={["macos","linux","windows"]} key={item=>item}>
        {name=><Action id={name()} label={name()} onPress={()=>choose(name())} />}
      </Each>
    </If>
    <If when={!!os()}><Toolbox /></If>
    <Text class="absolute top-0 left-0 text-sm opacity-0">{events()}</Text>
    <MessageLayer />
  </View>
}
mount(()=><Window id="main" titleBar={{style:"hidden",height:30}}>{Probe}</Window>)
