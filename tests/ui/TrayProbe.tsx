import { mount, signal, Text, View } from "nsh"
import { displays, Window } from "nsh/desktop"
import { Action } from "../../src/components/UI/index"
import { openTrayPanel } from "../../src/app/TrayPanel"

mount(() => {
  const active = signal(false)
  const open = () => {
    const display = displays().find((row) => row.primary)
    if (!display) return
    const { origin, size } = display.bounds
    openTrayPanel({ origin: { x: origin.x + size.width - 130, y: origin.y }, size: { width: 20, height: 20 } }, {
      power: () => ({ id: "power", label: active() ? "Running" : "Not Running", checked: active(),
        onSelect: () => active.set(!active()) }),
      groups: () => [{ id: "group-private", label: "Local Web", color: "#409eff", checked: active(), onSelect: () => active.set(!active()) }],
      services: () => [{ id: "service-redis", label: "Redis", icon: "redis", checked: active(), onSelect: () => active.set(!active()) },
        { id: "service-nginx", label: "Nginx", icon: "nginx", checked: false, disabled: true, onSelect: () => {} }],
      commands: () => [{ id: "show", label: "Show Main Window", onSelect: () => {
        Window.get("tray")?.close()
        Window.get("main")?.focus()
      } }, { id: "exit", label: "Exit", onSelect: () => Window.get("tray")?.close() }],
    })
  }
  return <Window id="main" title="Tray Probe">
    <View class="gap-2 p-4">
      <Action id="open-tray" label="Open tray" onPress={open} />
      <Text>{active() ? "Owner running" : "Owner stopped"}</Text>
    </View>
  </Window>
})
