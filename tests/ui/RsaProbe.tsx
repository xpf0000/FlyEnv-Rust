import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { createRsaTool } from "../../src/modules/Tools/RSAKeyGenerator"

const visible = signal(true)
const calls = signal(0)
const canceled = signal(0)
const tool = createRsaTool({
  async specific(name: string, job: { id: number }) {
    if (name === "startRsa") {
      calls.set(calls() + 1)
      return { id: calls() }
    }
    if (name === "cancelRsa") {
      canceled.set(job.id)
      return true
    }
    if (job.id === 1) throw new Error("fixture failure")
    if (job.id === 2 || job.id === 4) await new Promise(resolve => setTimeout(resolve, 1200))
    return { publicKey: "public-" + job.id, privateKey: "private-" + job.id }
  },
} as never)

mount(() => <Window id="main">
  <View class="flex-1">
    <Text>{"started " + calls()}</Text>
    <Text>{"canceled " + canceled()}</Text>
    <Button testID="leave" onPress={() => visible.set(false)}><Text>Leave</Text></Button>
    <If when={visible()}>{tool.page()}</If>
  </View>
</Window>)
