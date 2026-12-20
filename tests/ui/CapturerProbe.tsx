import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { createCapturerTool } from "../../src/modules/Tools/Capturer"

const last = signal("")
let picks = 0
const tool = createCapturerTool({
  async captureRequest(action, form) {
    last.set(action + (form ? "|" + form.dir + "|" + form.name + "|" + form.key.join("+") : ""))
    return { key: ["Meta", "G"], dir: "before", name: "flyenv-capturer-{timestamp}", trialStartTime: 0, locked: false, active: false }
  },
  async chooseCaptureDirectory() {
    return ++picks === 1 ? "" : "after"
  },
  async recordShortcut(enabled) {
    if (enabled) await new Promise<void>(resolve => setTimeout(resolve, 60))
    return []
  },
})

mount(() => <Window id="main">
  <View class="flex-1"><Text>{last()}</Text>{tool.page()}</View>
</Window>)
