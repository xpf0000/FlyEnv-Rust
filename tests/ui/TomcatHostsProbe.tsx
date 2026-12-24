import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { SystemHosts, type HostsWriter } from "../../src/modules/Hosts/SystemHosts"

function Probe() {
  const event = signal("preview")
  const restart = signal(0)
  let attempts = 0
  const writer: HostsWriter = {
    status: async () => ({ available: true, reason: null }),
    prepare: async args => ({ id:"ticket", digest:args.digest, path:"/private/fixture/hosts", action:args.action, changed:true }),
    cancel: async () => { event.set("cancelled"); return true },
    commit: async () => {
      if (++attempts === 1) throw Error("fixture denied")
      return {changed:true, warning:attempts === 2 ? "fixture warning" : null}
    },
  }
  return <View class="flex-1">
    <Text>{event()}</Text>
    <Text>{"restarts " + restart()}</Text>
    <SystemHosts writer={writer} close={() => event.set("closed")} onSynced={() => restart.set(restart()+1)}
      read={async () => ({ path:"/private/fixture/hosts",digest:"fixture",content:"original",entries:"site",merged:"original plus site",error:null })}/>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
