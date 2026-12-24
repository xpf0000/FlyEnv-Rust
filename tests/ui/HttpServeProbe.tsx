import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { Index } from "../../src/modules/HttpServe/Index"

function Probe() {
  const active = signal("")
  const calls = signal(0)
  const address = "http://192.168.0.1:8080/"
  const rows = [
    { path: "/a", run: false, port: 0, host: [] },
    { path: "/b", run: true, port: 8080, host: ["http://localhost:8080/", address, address] },
  ]
  const begin = (path: string) => {
    calls.update(n => n + 1)
    active.set(path)
  }
  const idle = () => {}
  return <View class="flex-1">
    <Index rows={rows} loading={false} choosing={false} choose={idle} retry={idle}
      watch={() => idle} dropped={idle} working={new Set([active()])}
      start={begin} stop={begin} remove={idle} openDirectory={idle}
      loadQr={async () => ""} saveQr={async () => {}} />
    <Text>{"calls " + calls()}</Text>
    <Action id="release" label="Release" onPress={() => active.set("")} />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
