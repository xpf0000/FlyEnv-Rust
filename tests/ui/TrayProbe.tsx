import { mount, signal, Text, View } from "nsh"
import { displays, Window } from "nsh/desktop"
import { Action } from "../../src/components/UI/index"
import { openTrayPanel } from "../../src/app/TrayPanel"
import { applyStartupVisibility, showMain } from "../../src/app/Tray"
import { settings } from "../../src/store/Preferences"

mount(() => {
  const active = signal(false)
  function restore() {
    settings.set({ ...settings(), autoHide: true })
    applyStartupVisibility()
    // The attached driver cannot click the system menu. Invoke the same
    // command after the host has published the hidden window state.
    setTimeout(showMain, 1500)
  }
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
        showMain()
      } }, { id: "exit", label: "Exit", onSelect: () => Window.get("tray")?.close() }],
    })
  }
  return <Window id="main" title="Tray Probe">
    <View class="gap-2 p-4">
      <Action id="open-tray" label="Open tray" onPress={open} />
      <Action id="focus-main" label="Focus main window" onPress={() => Window.get("main")?.focus()} />
      <Action id="restore-hidden" label="Restore the hidden main window" onPress={restore} />
      <Text>{active() ? "Owner running" : "Owner stopped"}</Text>
    </View>
  </Window>
})
