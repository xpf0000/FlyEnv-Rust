import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { createExitHandler } from "../../src/app/Lifecycle"
import { acknowledge, confirm } from "../../src/components/UI/confirm"
import { SystemHosts, type HostsWriter } from "../../src/modules/Hosts/SystemHosts"

function Probe() {
  const state = signal("none")
  let sent = false
  let dirty = false
  const exit = createExitHandler(
    () => [{ typeFlag:"fixture", label:{en:"Site",zh:"站点"}, moduleType:"other",
      icon:"module", asideIndex:0, isService:false, dirty:() => dirty }],
    changed => confirm("Quit FlyEnv", changed ? "Unsaved changes" : "Exit"),
    async () => { state.set("quit") },
    () => { state.set("error") },
  )
  const writer: HostsWriter = {
    stateChanged(changed) {
      dirty = changed
      if (changed) {
        void Promise.resolve().then(async () => {
          if (!dirty || sent) return
          sent = true
          await exit()
          if (state() !== "none") return
          state.set("stay")
          await acknowledge("Warning", "Installer timed out", "OK")
          state.set("acknowledged")
        })
      }
    },
    status: async () => ({ available:true, reason:null }),
    prepare: async () => { state.set("unexpected write"); throw Error("Editor should be blocked") },
    cancel: async () => false,
    commit: async () => { throw Error("Unexpected commit") },
  }
  return <View class="flex-1">
    <Text>{state()}</Text>
    <SystemHosts writer={writer} close={() => state.set("closed")}
      read={async () => ({path:"/private/fixture/hosts", digest:"fixture", content:"private initial", entries:"", merged:"private initial", error:null})} />
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
