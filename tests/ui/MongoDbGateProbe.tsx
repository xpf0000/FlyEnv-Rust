import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { createDbGate, DbGateButton } from "../../src/modules/MongoDB/DbGate"
import { locale } from "../../src/lang"

function Probe() {
  locale.set("zh-CN")
  const visible = signal(true)
  const opened = signal(0)
  const requests = signal(0)
  let pid = 100
  let finish: () => void
  const client = {
    specific: (op: string) => {
      if (op === "dbGateStatus") return Promise.resolve({phase: "installing"})
      requests.update(n => n + 1)
      return new Promise(resolve => {
        finish = () => resolve({url: "http://flyenv:" + "x".repeat(32) + "@127.0.0.1:3000"})
      })
    },
    status: async () => ({state: "running", pid}),
  }
  const panel = createDbGate(client as unknown as Parameters<typeof createDbGate>[0], () => true, () => pid, async () => {
    opened.update(n => n + 1)
    return {opened: true}
  })
  return <View class="flex-1 justify-center">
    <If when={visible()}><DbGateButton panel={panel} resolveNode={async () => false} /></If>
    <Action id="toggle" label="Toggle" onPress={() => visible.set(!visible())} />
    <Action id="install" label="Install" onPress={() => { void panel.open(); void panel.tick() }} />
    <Action id="finish" label="Finish" disabled={!panel.opening()} onPress={() => finish()} />
    <Action id="replace" label="Replace" onPress={() => { pid++; finish() }} />
    <Action id="dispose" label="Dispose" onPress={() => { panel.dispose(); finish() }} />
    <Text>{requests() + " requests, " + opened() + " opened"}</Text>
    <MessageLayer />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
