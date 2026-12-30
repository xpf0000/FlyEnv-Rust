import { platform, signal } from "nsh"
import { Application } from "nsh/desktop"
import { windowsPrivilege, privilegeError } from "../../../components/FlyEnvHelper/WindowsController"
import { messageError } from "../../../core/Notification"
import { saveSettings, settings } from "../../../store/Preferences"

// Login items outlive the tab. Never replay a system change because saving
// preferences failed. Re-read the actual state on each macOS mount.
const changing = signal(false)
const system = signal<boolean | undefined>(undefined)
let generation = 0

export async function readLogin() {
  if (platform.os !== "macos" || changing()) return
  const request = ++generation
  try {
    const enabled = await Application.launchAtLogin()
    if (request === generation) system.set(enabled)
  } catch {
    if (request === generation) system.set(undefined)
  }
}

export async function changeLogin(value: boolean) {
  if (changing()) return
  ++generation
  changing.set(true)
  try {
    if (platform.os === "windows") {
      await windowsPrivilege.login(value, autoLaunch => saveSettings({ autoLaunch }))
    } else {
      await Application.setLaunchAtLogin(value)
      if (platform.os === "macos") system.set(value)
      await saveSettings({ autoLaunch: value })
    }
  } catch (error) {
    if (platform.os === "windows") privilegeError(error)
    else messageError(error)
  } finally {
    changing.set(false)
  }
}

export const login = () => ({
  checked: system() ?? !!settings().autoLaunch,
  disabled: changing(),
  change: changeLogin,
})
