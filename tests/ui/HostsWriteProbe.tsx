import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { SystemHosts, type HostsWriter } from "../../src/modules/Hosts/SystemHosts"
import type { HostsPreparation } from "../../src/modules/Hosts/Wire"

function Probe() {
  let file = "private initial"
  let plan: HostsPreparation | undefined
  const events = signal("none")
  const add = (event: string) => events.set(events() + " " + event)
  const writer: HostsWriter = {
    status: async () => ({ available: true, reason: null }),
    prepare: async args => {
      add("prepare-" + args.action)
      plan = args
      return { id:"private-ticket", digest:args.digest, path:"/private/fixture/hosts", action:args.action, changed:true }
    },
    cancel: async _id => { plan = undefined; add("cancel"); return true },
    commit: async _id => {
      if (!plan) throw Error("No confirmation")
      add("commit-" + plan.action)
      if (plan.action === "replace") file = plan.content!
      else file = plan.action === "sync" ? "private site entries" : "private cleared"
      plan = undefined
      return {changed:true, warning:null}
    },
  }
  return <View class="flex-1">
    <Text>{events()}</Text>
    <SystemHosts writer={writer} close={() => add("close")}
      read={async () => ({ path:"/private/fixture/hosts",digest:"fixture",content:file,entries:"entries",merged:file + " entries",error:null })}/>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
