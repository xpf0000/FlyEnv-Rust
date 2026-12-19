import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { notices } from "../../src/core/Notification"
import { chmodCalculatorTool } from "../../src/modules/Tools/ChmodCalculator"
import { createEscapeHtmlTool } from "../../src/modules/Tools/EscapeHTML"
import { createTokenGeneratorTool } from "../../src/modules/Tools/TokenGenerator"

mount(() => {
  const tools = [createEscapeHtmlTool(), chmodCalculatorTool, createTokenGeneratorTool()]
  const active = signal(tools[0].id)
  return <Window id="main">
    <View class="flex-1 gap-3 p-3">
      <View class="flex-row gap-3">
        <Each of={tools} key={tool => tool.id}>
          {tool => <Action id={"open-" + tool().id} label={tool().label()} onPress={() => active.set(tool().id)} />}
        </Each>
      </View>
      <Text>{notices()[0]?.key ?? ""}</Text>
      <Each of={tools.filter(tool => tool.id === active())} key={tool => tool.id}>
        {tool => tool().page()}
      </Each>
    </View>
  </Window>
})
