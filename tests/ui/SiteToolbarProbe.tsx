import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { locale } from "../../src/lang"
import { createSiteNetwork } from "../../src/modules/Hosts/SiteNetwork"
import { SiteToolbar } from "../../src/modules/Hosts/Toolbar"
import type { SiteDnsStatus } from "../../src/modules/Hosts/Wire"

function Probe() {
  let value: SiteDnsStatus = {
    available:true, helper:"ready", domains:["test"], enabled:false, running:false, ipv6:true, writeHosts:true,
    revision:"1", port:1053, installed:[], conflicts:[], error:null,
  }
  const commits = signal(0)
  const imports = signal(0)
  let finish: (() => void) | undefined
  type Result = "success" | "warning" | "error" | "socket"
  let settle: ((result:Result) => void) | undefined
  const network = createSiteNetwork({
    read:async () => value,
    enroll:async () => { throw Error("Unexpected enrollment") },
    apply:async request => {
      if (value.revision !== request.revision) throw Error("Stale request")
      commits.update(n => n+1)
      const result = await new Promise<Result>(resolve => {settle = resolve})
      if (result === "error") throw Error("Rejected")
      if (result === "socket") throw Error("connect ENOENT /run/flyenv-helper/helper.sock")
      const preferencesError = result === "warning" ? "Disk full" : undefined
      value = {...value,...request,revision:String(commits()+1), ...{preferencesError},
        error:preferencesError ? "Network change applied, preferences not saved: " + preferencesError : null}
      return value
    },
  }, () => true)
  void network.status()
  return <View class="flex-1 p-3 gap-5">
    <SiteToolbar controls={{total:()=>2,loading:()=>false,disabled:()=>false,add(){},refresh:async()=>true}}
      network={network} tomcat={false} hasTomcat disabled={false} select={()=>{}} openHosts={()=>{}}
      openDns={()=>{}} commands={[]} />
    <Text>{"changes " + commits()}</Text>
    <Action label="Resolve" id="resolve" onPress={()=>settle?.("success")} />
    <Action label="Reject" id="reject" onPress={()=>settle?.("error")} />
    <Action label="Warning" id="warning" onPress={()=>settle?.("warning")} />
    <Action label="Socket" id="socket" onPress={()=>settle?.("socket")} />
    <Action label="Chinese" id="chinese" onPress={()=>locale.set("zh-CN")} />
    <Action label="Imported" id="import" onPress={() => void network.syncAfterImport(async () => {
      imports.update(n => n + 1)
      await new Promise<void>(resolve => { finish = resolve })
      return true
    })} />
    <Action label="Complete" id="finish" onPress={() => finish?.()} />
    <Text>{"imports " + imports()}</Text>
    <MessageLayer />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
