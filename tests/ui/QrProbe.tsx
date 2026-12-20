import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Button } from "nsh/base"
import { ColorPicker } from "../../src/components/UI"
import { createQrTool } from "../../src/modules/Tools/QRCodeGenerator"
import type { QrInput } from "../../src/modules/Tools/Wire"

const saved = signal("")
const waiting = signal(false)
const color = signal("#000000")
let finish: (() => void) | undefined
const tool = createQrTool({
  async specific(name: string, input: QrInput) {
    if (name !== "generateQr") throw new Error(name)
    if (input.text === "slow" || input.foreground !== "#000000ff") {
      waiting.set(true)
      await new Promise<void>(resolve => { finish = resolve })
    }
    return "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
  },
} as never, async input => { saved.set(input.text + "/" + input.foreground) })

mount(() => <Window id="main"><View class="flex-1 p-3">
  <Button testID="finish" onPress={() => finish?.()}><Text>{waiting() ? "Waiting" : "Idle"}</Text></Button>
  <ColorPicker testID="legacy" label="Color" value={color()} alpha
    onChange={value => color.set(value)} onClear={() => color.set("")} />
  <Text>{color()}</Text><Text>{saved()}</Text>
  {tool.page()}
</View></Window>)
