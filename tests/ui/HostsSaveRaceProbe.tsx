import { keymap, mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { SystemHosts, type HostsWriter } from "../../src/modules/Hosts/SystemHosts"
import { notices } from "../../src/core/Notification"
import { BackendError } from "../../src/bridge"
import type { HostsPreparation } from "../../src/modules/Hosts/Wire"

function Probe() {
  const events = signal("")
  const state = signal("")
  const record = (key: string) => events.set(events() + "/" + key)
  const path = "/private/etc/hosts"
  let content = "local"
  let digest = "initial"
  let plan: HostsPreparation | undefined
  let complete: (() => void) | undefined
  let count = 0
  let rejected = false
  let unreadable = false
  keymap.bind("mod+j", () => complete?.())
  const writer: HostsWriter = {
    stateChanged: (dirty, busy) => state.set(dirty && !busy && count ? "unsaved after commit" : "waiting"),
    status: async () => ({available:true,reason:null}),
    prepare: async args => {
      record(args.digest)
      if (args.digest !== digest) throw new BackendError("hostsChanged", "hosts changed; reload before saving")
      plan = args
      return { id:"ticket", action:args.action, path, changed:true, digest }
    },
    commit: async () => {
      const current = plan!
      plan = undefined
      count++
      record("commit")
      await new Promise<void>(resolve => { complete = resolve })
      complete = undefined
      unreadable = current.content!.includes("unreadable")
      const external = count !== 1 || current.content!.includes("external")
      content = external ? "external edit" : current.content!
      digest = external ? "external" : "saved"
      if (count === 1) {
        // A closing window can reject a notification after a successful
        // commit. This must not suppress the signed read-back.
        const history = Object.defineProperty([], Symbol.iterator, { value: () => {
          rejected = true
          throw Error("Message layer unavailable")
        } })
        notices.set(history)
      }
      return {changed:true,warning:null}
    },
    cancel: async () => { record("cancel"); return true },
  }
  return <View class="flex-1">
    <Text>{events()}</Text>
    <Text>{state()}</Text>
    <SystemHosts writer={writer} close={() => record("close")} read={async () => {
      if (count === 1) {
        notices.set([])
        if (!rejected) throw Error("Missing success notification")
      }
      record("read")
      if (unreadable) throw Error("unavailable")
      return {path,content,digest,entries:"",merged:content,error:null}
    }}/>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
