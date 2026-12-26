import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { createSiteNetwork } from "../../src/modules/Hosts/SiteNetwork"
import { SiteToolbar } from "../../src/modules/Hosts/Toolbar"
import type { SiteDnsStatus } from "../../src/modules/Hosts/Wire"

function Probe() {
  let value: SiteDnsStatus = {
    available:true, helper:"ready", domains:["test"], enabled:false, running:false, ipv6:true, writeHosts:true,
    revision:"1", port:1053, installed:[], conflicts:[], error:null,
  }
  const commits = signal(0)
  let settle: ((ok:boolean) => void) | undefined
  const network = createSiteNetwork({
    read:async () => value,
    enroll:async () => { throw Error("Unexpected enrollment") },
    apply:async request => {
      if (value.revision !== request.revision) throw Error("Stale request")
      commits.update(n => n+1)
      const ok = await new Promise<boolean>(resolve => {settle = resolve})
      if (!ok) throw Error("Rejected")
      value = {...value,...request,revision:String(commits()+1)}
      return value
    },
  }, () => true)
  void network.status()
  return <View class="flex-1 p-3 gap-5">
    <SiteToolbar controls={{total:()=>2,loading:()=>false,disabled:()=>false,add(){},refresh:async()=>true}}
      network={network} tomcat={false} hasTomcat disabled={false} select={()=>{}} openHosts={()=>{}}
      openDns={()=>{}} commands={[]} />
    <Text>{"changes " + commits()}</Text>
    <Action label="Resolve" id="resolve" onPress={()=>settle?.(true)} />
    <Action label="Reject" id="reject" onPress={()=>settle?.(false)} />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
