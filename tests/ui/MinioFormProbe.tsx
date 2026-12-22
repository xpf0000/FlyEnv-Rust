import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Configuration } from "../../src/components/Conf"
import { DocumentController } from "../../src/core/Module/DocumentController"
import { Common } from "../../src/modules/Minio/Common"
import { Common as Mailpit } from "../../src/modules/Mailpit/Common"
import { Action } from "../../src/components/UI"
import { applyAppearance } from "../../src/theme"
import { locale } from "../../src/lang"

function Probe() {
  const target = signal("")
  const common = signal(false)
  const saved = signal("")
  const writes = signal(0)
  const read = async () => ({ path: target() + ".conf", text: saved(), revision: String(writes()) })
  const document = new DocumentController({
    read,
    save: async text => {
      saved.set(text)
      writes.update(n => n + 1)
      return read()
    },
    discard: async () => true,
    saved: () => {},
    fail: cause => { throw cause },
  })
  const tools = {
    reveal: async () => {},
    importFile: async () => null,
    exportFile: async () => false,
    defaults: async () => null,
    readMode: async () => common(),
    setMode: async (selected: boolean) => { common.set(selected); return selected },
  }
  const enter = (name: string) => {
    const dark = name === "zh"
    applyAppearance(dark ? "dark" : "light", "blue", undefined, "vs-dark")
    locale.set(dark ? "zh-CN" : "en")
    target.set(name)
  }
  return <View class="flex-1 bg-background">
    <If when={!!target()} else={
      <>
        <Action id="en" label="English" onPress={() => enter("en")} />
        <Action id="zh" label="中文" onPress={() => enter("zh")} />
        <Action id="plain" label="Mailpit" onPress={() => enter("plain")} />
        <Text>{"Writes " + writes()}</Text>
        <Text>{"Saved " + saved()}</Text>
      </>
    }>
      <Configuration editorId="source" language="conf" tools={tools} document={document}
        userFile={{ reloadNeeded: () => false }}
        common={setValid => target() === "plain"
          ? <Mailpit document={document} setValid={setValid} />
          : <Common document={document} setValid={setValid} />} />
      <Action id="close" label="Close" onPress={() => target.set("")} />
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
