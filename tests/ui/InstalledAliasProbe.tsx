import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { AliasDialogs } from "../../src/components/ServiceManager/AliasDialogs"
import { Action } from "../../src/components/UI"
import { locale } from "../../src/lang"

const item = { bin: "/bin/ruby", installDir: "/bin", source: "fixture", version: "3.3.5" }
const cli = [
  { version: "8.4.23", command: "/opt/local/bin/php84", bin: "/opt/local/sbin/php-fpm84" },
  { version: "8.3.32", command: "/private/tmp/flyenv-composer/php/8.3.32/bin/php", bin: "/private/tmp/flyenv-composer/php/8.3.32/sbin/php-fpm" },
]
function alias(id: string, name: string, program?: typeof cli[number], composer = false) {
  const root = composer ? "/private/tmp/flyenv-composer" : "/private/tmp/flyenv-ruby-perl"
  return { id, name, path: root + "/alias/" + name,
    interpreter: program ? { bin: program.command, version: program.version } : null }
}

function Probe() {
  const opened = signal(true)
  const rows = signal<ReturnType<typeof alias>[]>([])
  const calls = signal(0)
  const revealed = signal("")
  const composer = signal(false)
  const options = signal(cli)
  const binding = signal("")
  const interpreters = {
    title: () => locale() === "en" ? "PHP Version" : "PHP版本",
    column: () => locale() === "en" ? "PHP Version" : "php版本",
    system: () => locale() === "en" ? "Use default PHP version" : "使用默认PHP版本",
    versionLabel: (version: string) => "php-" + version,
    options,
    reveal: async (id: string) => { revealed.set("interpreter " + id) },
  }
  const change = async (id: string | null, name: string | null, interpreter?: string | null) => {
    calls.update(count => count + 1)
    if (name === "declined") return false
    if (name === "pending") await new Promise(resolve => setTimeout(resolve, 2000))
    const program = options().find(row => row.bin === interpreter)
    if (interpreter && !program) throw Error("Not an installation bin")
    binding.set(interpreter ?? "system")
    const others = rows().filter(row => row.id !== id)
    rows.set(name ? [alias(id ?? String(calls()), name, program, composer()), ...others] : others)
    return true
  }
  return (
    <View class="flex-1">
      <Text>{"calls " + calls()}</Text>
      <Text>{"revealed " + revealed()}</Text>
      <Text>{"binding " + binding()}</Text>
      <Action label="Composer" onPress={() => { composer.set(true); opened.set(true) }} />
      <Action label="Same version" onPress={() => {
        composer.set(true)
        options.set([cli[0], { ...cli[1], version: cli[0].version }])
        locale.set("zh-CN")
        opened.set(true)
      }} />
      <Action label="Absent" onPress={() => {
        composer.set(true)
        rows.set([alias("saved", "bound", cli[1], true)])
        options.set([cli[0]])
        opened.set(true)
      }} />
      <Action label="Chinese" onPress={() => { locale.set("zh-CN"); opened.set(true) }} />
      <Action label="Many" onPress={() => {
        rows.set(Array.from({length: 40}, (_, i) => alias(String(i), "cmd" + i)))
        opened.set(true)
      }} />
      <If when={opened()}>
        <AliasDialogs module={composer() ? "composer" : "ruby"} item={composer() ? { ...item, version: "2.8.7" } : item}
          rows={rows} change={change} interpreters={composer() ? interpreters : undefined}
          reveal={async id => { revealed.set(id) }} close={() => opened.set(false)} />
      </If>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
