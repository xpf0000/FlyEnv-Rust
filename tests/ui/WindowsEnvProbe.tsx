// Run the actual tool in its normal container. All platform operations are
// in-memory equivalents, including the folder picker and System Properties.
import { mount, signal, Text, View, windowSize } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { locale } from "../../src/lang"
import { createToolsModule } from "../../src/modules/Tools/Module"
import { createEnvironment } from "../../src/modules/Tools/WindowsEnv/Controller"
import { environmentDefinition } from "../../src/modules/Tools/WindowsEnv/Index"
import { applyAppearance } from "../../src/theme"

function Probe() {
  const rows = [
    {path:"%SystemRoot%\\system32",raw:"C:\\Windows\\system32",error:false},
    {path:"C:\\FlyEnv\\bin",raw:"C:\\FlyEnv\\bin",error:false},
    {path:"%MISSING%",raw:"%MISSING%",error:true},
  ]
  const ready = signal(false)
  const event = signal("")
  const pick = "C:\\New\\long-path-with-spaces-and-extra-segments-for-the-table-overflow-test\\bin"
  const snapshot = rows.map(row=>row.path).join(";")
  let saved = false
  const owner = createEnvironment({
    list:async () => ({
      list:saved ? [{path:pick,raw:pick,error:false},...rows] : rows,
      rawPath:saved ? pick + ";" + snapshot : snapshot,
    }),
    update:async ({paths,expectedPath}) => {
      if (expectedPath!==snapshot || paths.join(";")!==pick+";"+snapshot || saved) throw Error("Incorrect update")
      saved = true
      event.set("saved")
      return true
    },
    choose:async()=>pick, check:async path=>path===pick ? pick : "",
    open:async path=>{ event.set("open " + path); return path===rows[1].path },
    properties:async()=>{event.set("sysdm");return true},
    copy:value=>event.set("copy "+value),
    error:()=>event.set("error"), invalid:()=>event.set("invalid"), conflict:()=>event.set("conflict"),
  })
  function choose() {
    const dark = windowSize().width === 800
    applyAppearance(dark ? "dark" : "light", dark ? "#409eff" : "#1573e6")
    locale.set(dark ? "zh-CN" : "en")
    ready.set(true)
  }
  function Toolbox() {
    return createToolsModule({environment:environmentDefinition(owner)}).page!()
  }
  return <View class="flex-1 bg-background py-5 pr-[22px]"
    style={{paddingLeft:14+(windowSize().width===800 ? 45 : 280)}}>
    <If when={!ready()}><Action id="windows" label="Windows" onPress={choose} /></If>
    <If when={ready()}><Toolbox /></If>
    <Text class="absolute top-0 left-0 text-sm opacity-0">{event()}</Text>
    <MessageLayer />
  </View>
}
mount(()=><Window id="main" titleBar={{style:"hidden",height:30}}>{Probe}</Window>)
