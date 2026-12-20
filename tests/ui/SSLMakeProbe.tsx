import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { createSslTool } from "../../src/modules/Tools/SSLMake"
import type { SslRequest } from "../../src/modules/Tools/Wire"

let complete: (() => void) | undefined
const visible = signal(true)
const sent = signal("")
const tool = createSslTool({
  async specific(name: string, args: SslRequest) {
    if (name !== "sslMake") throw new Error(name)
    await new Promise<void>(resolve => { complete = resolve })
    sent.set(args.domains + " " + args.savePath)
    return "/tmp/Fixture.crt"
  },
} as never)

mount(() => <Window id="main"><View class="flex-1 p-3">
  <Button testID="toggle" onPress={() => visible.set(!visible())}><Text>Toggle</Text></Button>
  <Button testID="finish" onPress={() => complete?.()}><Text>Finish</Text></Button>
  <Text>{sent()}</Text>
  <If when={visible()}>
    <View class="h-[55px] flex-row"><tool.Header /></View>
    {tool.page()}
  </If>
  {tool.prompt()}
</View></Window>)
