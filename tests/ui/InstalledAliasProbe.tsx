import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { AliasDialogs } from "../../src/components/ServiceManager/AliasDialogs"
import { Action } from "../../src/components/UI"
import { locale } from "../../src/lang"

const item = { bin: "/bin/ruby", installDir: "/bin", source: "fixture", version: "3.3.5" }
const alias = (id: string, name: string) => ({ id, name, path: "/private/tmp/flyenv-ruby-perl/alias/" + name })

function Probe() {
  const opened = signal(true)
  const rows = signal<ReturnType<typeof alias>[]>([])
  const calls = signal(0)
  const revealed = signal("")
  const change = async (id: string | null, name: string | null) => {
    calls.update(count => count + 1)
    if (name === "declined") return false
    if (name === "pending") await new Promise(resolve => setTimeout(resolve, 2000))
    const others = rows().filter(row => row.id !== id)
    rows.set(name ? [alias(id ?? String(calls()), name), ...others] : others)
    return true
  }
  return (
    <View class="flex-1">
      <Text>{"calls " + calls()}</Text>
      <Text>{"revealed " + revealed()}</Text>
      <Action label="Chinese" onPress={() => { locale.set("zh-CN"); opened.set(true) }} />
      <Action label="Many" onPress={() => {
        rows.set(Array.from({length: 40}, (_, i) => alias(String(i), "cmd" + i)))
        opened.set(true)
      }} />
      <If when={opened()}>
        <AliasDialogs module="ruby" item={item} rows={rows} change={change}
          reveal={async id => { revealed.set(id) }} close={() => opened.set(false)} />
      </If>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
