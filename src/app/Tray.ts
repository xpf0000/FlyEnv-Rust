import { cleanup, effect, platform } from "nsh"
import { Application, Tray, Window, type MenuItem } from "nsh/desktop"
import stoppedIcon from "../../assets/tray.png"
import runningIcon from "../../assets/tray-active.png"
import type { AppModules, ModuleDefinition } from "../core/AppModules"
import { fail } from "../core/Notification"
import { locale, registerMessages, t } from "../lang"
import type { StartupGroupMenu } from "../modules/StartupGroup/Power"

registerMessages("tray", {
  show: ["Show Main Window", "显示主界面"],
  exit: ["Exit", "退出"],
  notRunning: ["Not Running", "未运行"],
  more: ["More", "更多"],
})

export const supportsTray = ["macos", "windows", "linux"].includes(platform.os)

function showMain() {
  Window.get("main")?.focus()
}

export function installTray(modules: AppModules, power: StartupGroupMenu, requestExit: () => Promise<void>) {
  if (!supportsTray) return
  const stopReopen = Application.on("reopen", showMain)
  const ready = () => !modules.visibility || modules.visibility.state() === "ready"
  const toggle = async (module: ModuleDefinition) => {
    const service = module.service
    const available = () => ready() && modules.navigation().includes(module) && !service?.disabled()
    if (!service || !available()) return
    try {
      if (await module.initialize?.() === false) return
      if (available()) service.toggle()
    } catch (error) {
      fail(error)
    }
  }
  effect(() => {
    const groups = ready() ? power.groups() : []
    const visibleServices = ready() ? modules.navigation().filter((module) => module.isTray && module.service) : []
    const active = modules.all().some((module) => module.service?.running()) || groups.some((group) => group.running)
    const entries: MenuItem[] = []
    const separator: MenuItem = { type: "separator" }
    if (ready()) {
      const running = power.running()
      entries.push({
        label: t(running ? "running" : "tray.notRunning"),
        checked: running,
        disabled: power.disabled(),
        onSelect: () => { if (ready()) void power.toggle() },
      })
    }
    const controls: MenuItem[] = [
      ...groups.map((group) => ({
        label: group.name,
        checked: group.running,
        disabled: group.disabled,
        onSelect: () => { if (ready()) void power.toggleNamed(group.id) },
      })),
      ...visibleServices.map((module) => ({
        label: locale() === "zh-CN" ? module.label.zh : module.label.en,
        checked: module.service!.running(),
        disabled: module.service!.disabled(),
        onSelect: () => { void toggle(module) },
      })),
    ]
    const visible = controls.slice(0, 14)
    if (visible.length) entries.push(separator, ...visible)
    if (controls.length > visible.length)
      entries.push({ label: t("tray.more"), submenu: controls.slice(visible.length) })
    if (entries.length) entries.push(separator)
    entries.push(
      { label: t("tray.show"), onSelect: showMain },
      { label: t("tray.exit"), onSelect: () => { showMain(); void requestExit() } },
    )
    Tray.set({ tooltip: "FlyEnv", icon: active ? runningIcon : stoppedIcon, menu: entries })
  })
  cleanup(() => {
    stopReopen()
    Tray.set(null)
  })
}
