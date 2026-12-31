import { mount, View } from "nsh"
import { Window } from "nsh/desktop"
import { Configuration } from "../../src/components/Conf"
import { Action } from "../../src/components/UI/index"
import { DocumentController } from "../../src/core/Module/DocumentController"

function Probe() {
  let release: () => void = () => {}
  const ready = new Promise<void>(resolve => { release = resolve })
  const document = new DocumentController({
    read: async () => {
      await ready
      return { path: "/fixture/main.conf", text: "value = true", revision: "0" }
    },
    save: async () => { throw Error("Unexpected save") },
    discard: async () => true,
    saved: () => {},
    fail: error => { throw error },
  })
  return <View class="flex-1">
    <Action id="finish-loading" label="Finish loading" onPress={() => release()} />
    <Configuration editorId="loading-editor" fileCard document={document}
      tools={{
        defaults: async () => "value = true",
        reveal: async () => {},
        importFile: async () => null,
        exportFile: async () => false,
        readMode: async () => false,
        setMode: async mode => mode,
      }} />
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
