import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { PanelButton } from "../../src/components/UI/PanelButton"

function Probe() {
  const phase = signal("ready")
  const attempts = signal(0)
  return (
    <View class="flex-1 flex-row items-center justify-center gap-3">
      <PanelButton id="panel" label={phase()} opening={phase() === "opening"}
        failed={phase() === "failed"} disabled={phase() === "locked"}
        onPress={() => { attempts.update(v => v + 1); phase.set("opening") }} />
      <Text testID="after" class="w-10">{String(attempts())}</Text>
      <Button testID="fail" onPress={() => phase.set("failed")}><Text>Fail</Text></Button>
      <Button testID="lock" onPress={() => phase.set("locked")}><Text>Lock</Text></Button>
    </View>
  )
}

mount(() => <Window id="main">{Probe}</Window>)
