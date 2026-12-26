import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { siteEngines } from "../../src/modules/Hosts/SiteEngines"
import { SiteLogs, type SiteServer } from "../../src/modules/Hosts/SiteLogs"

function Probe() {
  const events = signal<string[]>([])
  const mode = signal<"cold" | "hidden" | "ready">("cold")
  const logs = signal(false)
  const replies: Array<() => void> = []
  const state = siteEngines(engine => {
    if (engine === "nginx") return true
    if (engine === "frankenphp") return false
    if (engine === "apache" && mode() !== "cold") return mode() === "ready"
    return undefined
  }, (engines, current) => {
    events.set([...events(), engines.join("+")])
    return new Promise<SiteServer[]>(resolve => {
      replies.push(() => {
        events.set([...events(), current() ? "answer" : "late"])
        // The first query contains Apache and deliberately returns no Caddy.
        resolve(engines.includes("apache") ? ["apache"] : ["caddy"])
      })
    })
  })
  const selected = signal("")
  return <View class="flex-1">
    <Text>{"events " + events().join(",")}</Text>
    <Text>{"shown " + (["nginx", "apache", "caddy", "frankenphp"] as const).filter(state.installed).join(",")}</Text>
    <Button testID="load" onPress={() => {state.observe(true); state.observe(true); state.observe(true, true)}}><Text>Load</Text></Button>
    <Button testID="hide" onPress={() => {mode.set("hidden"); state.observe(true)}}><Text>Hide</Text></Button>
    <Button testID="ready" onPress={() => {mode.set("ready"); state.observe(true)}}><Text>Ready</Text></Button>
    <Button testID="last" onPress={() => replies.pop()?.()}><Text>Reply</Text></Button>
    <Button testID="leave" onPress={() => state.observe(false)}><Text>Leave</Text></Button>
    <Button testID="log" onPress={() => logs.set(true)}><Text>Log</Text></Button>
    <Text>{"selected " + selected()}</Text>
    <If when={logs()}>
      <SiteLogs target={{id:"a", name:"test.local", revision:"one"}} installed={state.installed}
        close={() => logs.set(false)} kind={async () => {
          await state.ready()
          return "nginx-access"
        }} request={async arg => {
          selected.set(arg.kind)
          if (replies.length) replies.pop()?.()
          return {path:"/private/" + arg.kind, exists:true, reset:true, text:arg.kind, cursor:null}
        }} />
    </If>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
