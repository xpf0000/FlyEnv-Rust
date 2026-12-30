import { cleanup, mount, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { commands } from "../../src/components/ServiceManager/Commands"
import { versionsTab } from "../../src/modules/Nodejs/Versions/Index"
import { locale } from "../../src/lang"

function Probe() {
  locale.set("en")
  const root="C:\\FlyEnv\\app\\nodejs"
  const target=root+"\\v21.0.0"
  const row={bin:target+"\\node.exe",version:"21.0.0",removalIdentity:null}
  const {tab,state}=versionsTab(async()=>false,async()=>{})
  cleanup(state.dispose)
  // Only the backend responses are fixtures. Keep the regular version list
  // and command binding checks, including the non-NTFS saved path.
  commands.state.set({revision:"A",managed:[target],inherited:[target],isolated:false,aliases:[],
    refreshError:null,completed:[],failures:[]})
  const local={root,versions:[row],arm:false,legacyBinding:false,legacyCurrent:null,warnings:[]}
  state.enter=()=>state.local.set(local)
  return <View class="flex-1 p-4">
    <Action label="Bind" id="bind" onPress={()=>state.local.set({...local,legacyBinding:true,legacyCurrent:row.bin})}/>
    {tab.page()}
  </View>
}
mount(()=><Window id="main">{Probe}</Window>)
