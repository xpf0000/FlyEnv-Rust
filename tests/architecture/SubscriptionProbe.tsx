import { cleanup, mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { FlyEnv } from "flyenv-native"
import { Action } from "../../src/components/UI"

function Probe() {
  const events = signal(0)
  let stop: (() => void) | undefined
  const watch = () => {
    stop?.()
    stop = FlyEnv.watchTransfer("nginx", value => {
      if (JSON.parse(value).state === "idle") events.update(n => n + 1)
    })
  }
  cleanup(() => stop?.())
  return <View>
    <Action id="watch" label="Subscribe" onPress={watch}/>
    <Action id="cancel" label="Cancel" onPress={() => { stop?.(); stop = undefined }}/>
    <Action id="immediate" label="Subscribe and immediately cancel" onPress={() => { watch(); stop?.() }}/>
    <Text>{"Events " + events()}</Text>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
