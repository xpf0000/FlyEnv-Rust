import { mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import { Segments } from "../../src/components/UI/index"

function Probe() {
  const count = signal(3)
  const selected = signal("Static")
  const sources = ["Static", "Homebrew", "MacPorts"].map(title => ({ title, value: title }))
  return <View class="flex-1 items-start p-4 bg-card">
    <Segments joined="small" itemHeight={22} onCard items={sources.slice(0, count())}
      value={selected()} onChange={selected.set} />
    <Segments items={["1", "2", "3"].map(title => ({ title, value: title }))}
      value={String(count())} onChange={value => count.set(Number(value))} />
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
