import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { SystemHosts } from "../../src/modules/Hosts/SystemHosts"
import type { SystemHostsPreview } from "../../src/modules/Hosts/Wire"

function Probe() {
  const opened = signal(true)
  const completed = signal(false)
  let attempts = 0
  let release: (() => void) | undefined
  const value = (content: string): SystemHostsPreview =>
    ({path: "/test/hosts", content, digest: "fixture", entries: "", merged: content, error: null})
  const read = async () => {
    attempts++
    if (attempts === 1) throw Error("Test file read denied")
    if (attempts === 3) return new Promise<SystemHostsPreview>(resolve => {
      release = () => resolve(value("old read"))
    })
    if (attempts === 4) {
      setTimeout(() => {
        release?.()
        completed.set(true)
      }, 150)
    }
    if (attempts === 5) return {
      ...value("current file with unmatched marker"), entries: "127.0.0.1     planned.invalid",
      merged: null, error: "Ambiguous FlyEnv hosts markers",
    }
    return value("current file read " + attempts)
  }
  return <View class="flex-1">
    <Action id="probe-open" label="Open" onPress={() => opened.set(true)}/>
    <Text>{completed() ? "old request completed" : "waiting"}</Text>
    <If when={opened()}><SystemHosts read={read} close={() => opened.set(false)}/></If>
    <Text>System hosts test</Text>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
