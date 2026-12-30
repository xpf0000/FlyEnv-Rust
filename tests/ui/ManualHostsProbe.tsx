import { mount, platform, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { SystemHosts, type HostsWriter } from "../../src/modules/Hosts/SystemHosts"
import { BackendError } from "../../src/bridge"
import { message, notices } from "../../src/core/Notification"
import type { HostsPreparation, SystemHostsPreview } from "../../src/modules/Hosts/Wire"

function Probe() {
  const win = platform.os === "windows"
  const path = win ? "D:\\Windows\\System32\\drivers\\etc\\hosts" : "/etc/hosts"
  const calls = signal("")
  const record = (name: string) => calls.set(calls() + "/" + name)
  let reads = 0
  let writes = 0
  let plan: HostsPreparation | undefined
  const source = (content: string, digest:string): SystemHostsPreview =>
    ({ path, content, digest, entries: "", merged: content, error: null })
  const writer: HostsWriter = {
    status: async () => ({available:true, reason:null, path}),
    prepare: async request => {
      record(request.digest)
      plan = request
      return { id:"private", path, digest:request.digest, changed:true, action:request.action }
    },
    commit: async () => {
      const submitted = plan!.content!
      plan = undefined
      record("commit")
      if (++writes === 1) throw new BackendError(win ? "elevation_uac_cancelled" : "helperRejected", "write denied")
      if (win && submitted.includes("withdraw ")) throw new BackendError("windows_choice_cancelled","Cancel")
      if (win) return {changed:true, warning:null, saved:source(submitted,"second")}
      return {changed:true, warning:null}
    },
    cancel: async () => { record("cancel"); return true },
  }
  return <View class="flex-1">
    <Text>{calls()}</Text>
    <Text>{notices().slice().reverse().map(message).join("|")}</Text>
    <SystemHosts writer={writer} close={() => record("close")} read={async () => {
      record("read")
      reads++
      if (win ? reads === 2 : reads === 1) return source("private original","first")
      throw Error("private unformatted read error")
    }} />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
