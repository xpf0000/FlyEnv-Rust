import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import Aside from "../../src/app/layout/Aside"
import { AppModules, type ModuleDefinition } from "../../src/core/AppModules"

function Probe() {
  const running = signal(false)
  const row = (id: string): ModuleDefinition => ({
    typeFlag: id,
    moduleType: "other",
    label: { en: id, zh: id },
    icon: "module",
    asideIndex: 0,
    isService: false,
  })
  const modules = new AppModules("macOS", [
    row("current"),
    {
      ...row("second"),
      isService: true,
      capabilities: ["service"],
      service: { running, disabled: () => false, toggle: () => running.update((v) => !v) },
    },
  ])
  modules.select("current")
  return (
    <View class="flex-1 flex-row">
      <Aside
        modules={modules}
        folded={false}
        navigate={(id) => modules.select(id)}
        activity={() => {}}
      />
      <Text>{modules.activeId() + " / " + (running() ? "running" : "stopped")}</Text>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
