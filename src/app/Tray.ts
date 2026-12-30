import { cleanup, computed, effect, platform } from "nsh"
import { Application, Menu, Tray, Window, type MenuItem } from "nsh/desktop"
import stoppedIcon from "../../assets/tray.png"
import runningIcon from "../../assets/tray-active.png"
import stoppedRowIcon from "../../assets/tray-state-stopped.png"
import runningRowIcon from "../../assets/tray-state-running.png"
import type { AppModules, ModuleDefinition, StartupGroupMenu } from "../core/AppModules"
import { fail } from "../core/Notification"
import { localizedLabel, registerMessages, t } from "../lang"
import { FlyEnv } from "flyenv-native"
import { settings, trayStyle } from "../store/Preferences"
import { openTrayPanel, type TrayEntry } from "./TrayPanel"

registerMessages("tray", {
  show: ["Show Main Window", "显示主界面"],
  exit: ["Exit", "退出"],
  notRunning: ["Not Running", "未运行"],
  more: ["More", "更多"],
})

export const supportsTray = ["macos", "windows", "linux"].includes(platform.os)

let hiddenAtLaunch = false

export function applyStartupVisibility() {
  if (!supportsTray || !settings().autoHide) return
  const main = Window.get("main")
  if (!main) return
  hiddenAtLaunch = true
  main.hide()
  if (platform.os === "macos") FlyEnv.setDockVisibility("hidden")
}

export function showMain() {
  if (hiddenAtLaunch && platform.os === "macos") FlyEnv.setDockVisibility("visible")
  hiddenAtLaunch = false
  Window.get("main")?.focus()
}

function classicControl(entry: TrayEntry): MenuItem {
  return {
    label: entry.label,
    disabled: entry.disabled,
    icon: entry.checked ? runningRowIcon : stoppedRowIcon,
    onSelect: entry.onSelect,
  }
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
  const dismiss = () => Window.get("tray")?.close()
  const defaultControl = computed<TrayEntry | undefined>(() => {
    if (!ready()) return
    const running = power.running()
    return {
      id: "power",
      label: t(running ? "running" : "tray.notRunning"),
      checked: running,
      disabled: power.disabled(),
      onSelect: () => { if (ready()) void power.toggle() },
    }
  })
  const groups = computed<TrayEntry[]>(() => ready() ? power.groups().map((group) => ({
    id: "group-" + group.id,
    label: group.name,
    color: group.color,
    checked: group.running,
    disabled: group.disabled,
    onSelect: () => { if (ready()) void power.toggleNamed(group.id) },
  })) : [])
  const services = computed<TrayEntry[]>(() => {
    if (!ready()) return []
    return modules.navigation().flatMap((module) => {
      const service = module.service
      if (!module.isTray || !service) return []
      return [{
        id: "service-" + module.typeFlag,
        label: localizedLabel(module.label),
        icon: module.icon,
        checked: service.running(),
        disabled: service.disabled(),
        onSelect: () => { void toggle(module) },
      }]
    })
  })
  const commands = computed<TrayEntry[]>(() => [
    { id: "show", label: t("tray.show"), onSelect: () => { dismiss(); showMain() } },
    { id: "exit", label: t("tray.exit"), onSelect: () => { dismiss(); showMain(); void requestExit() } },
  ])
  const menu = computed(() => {
    const entries: MenuItem[] = []
    const separator: MenuItem = { type: "separator" }
    const power = defaultControl()
    if (power) entries.push(classicControl(power))
    const named = groups()
    const serviceEntries = services()
    if (entries.length && (named.length || serviceEntries.length)) entries.push(separator)
    entries.push(...named.map(classicControl))
    if (named.length && serviceEntries.length) entries.push(separator)
    entries.push(...serviceEntries.map(classicControl))
    let count = 0
    const overflow = entries.findIndex((entry) => entry !== separator && ++count > 15)
    if (overflow >= 0) {
      const submenu = entries.splice(overflow)
      if (entries.at(-1) === separator) entries.pop()
      entries.push({ label: t("tray.more"), submenu })
    }
    if (entries.length) entries.push(separator)
    return [...entries, ...commands()]
  })
  effect(() => {
    if (trayStyle() === "classic") dismiss()
  })
  effect(() => {
    const active = modules.all().some((module) => module.service?.running()) || groups().some((group) => group.checked)
    Tray.set({
      tooltip: "FlyEnv", icon: active ? runningIcon : stoppedIcon, menu: menu(),
      onClick: trayStyle() === "modern" ? ({ bounds }) => {
        if (bounds) openTrayPanel(bounds, { power: defaultControl, groups, services, commands })
        else void Menu.popup(menu()).catch(fail)
      } : undefined,
    })
  })
  cleanup(() => {
    stopReopen()
    Tray.set(null)
  })
}
