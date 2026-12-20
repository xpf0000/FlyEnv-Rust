import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { createRsaTool } from "../../src/modules/Tools/RSAKeyGenerator"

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
    if (job.id === 2) await new Promise(resolve => setTimeout(resolve, 1200))
    return { publicKey: "public-" + job.id, privateKey: "private-" + job.id }
  },
} as never)

mount(() => <Window id="main">
  <View class="flex-1">
    <Text>{"started " + calls()}</Text>
    <Text>{"canceled " + canceled()}</Text>
    {tool.page()}
  </View>
</Window>)
