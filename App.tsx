import { checkAtStartup } from "./src/app/AutoUpdate"
import { settings } from "./src/store/Preferences"
import { floatingActionsVisible } from "./src/store/FloatingActions"
import { mount, platform } from "nsh"
import { Application, displays, Menu, Window } from "nsh/desktop"
import AppShell from "./src/app/AppShell"
import { FloatingActions } from "./src/app/FloatingActions"
import { modules, tools, sessions, requestExit, closeSessions, groupPower, desktopStartup } from "./src/app/Composition"
import { applyStartupVisibility, installTray, showMain, supportsTray } from "./src/app/Tray"

import { helper } from "./src/components/FlyEnvHelper/Controller"
import { HelperDialog } from "./src/components/FlyEnvHelper/Index"
import { WindowsChoice } from "./src/components/FlyEnvHelper/Windows"
import { windowsPrivilege } from "./src/components/FlyEnvHelper/WindowsController"
import { onHelperUnavailable } from "./src/bridge"
import { onSelectedFileChoice } from "./src/bridge/SelectedFiles"

if (platform.os === "windows") onSelectedFileChoice(windowsPrivilege.picked)

onHelperUnavailable(reason => {
  if (platform.os !== "windows" || windowsPrivilege.canRequestInstall()) void helper.need(reason)
})

Application.on("quitRequest", () => {
  if (supportsTray && Window.get("main")?.state()?.visible === false)
    showMain()
  void requestExit()
})
Application.on("quit", async () => {
  windowsPrivilege.dispose()
  await closeSessions()
})
if (platform.os !== "macos") Menu.setMenuBar("autoHide")

function settingsLoaded() {
  applyStartupVisibility()
  void checkAtStartup(settings().autoCheck)
}

mount(() => {
  installTray(modules, groupPower, requestExit)
  const workArea = displays().find((d) => d.primary)?.visibleBounds.size
  const xScale = workArea && workArea.width < 1280 ? 0.875 : 1
  const yScale = workArea && workArea.height < 800 ? 0.875 : 1
  return (
    <Window
      id="main"
      title="FlyEnv"
      defaultSize={{ width: 1200 * xScale, height: 800 * yScale }}
      minSize={{ width: 800 * xScale, height: 600 * yScale }}
      titleBar={platform.os === "macos" ? { style: "hidden", height: 30 } : { style: "default" }}
      closeOnPress={false}
      onClosePress={() => {
        if (supportsTray) Window.get("main")?.hide()
        else void requestExit()
      }}
      restoreBounds
    >
      <AppShell groupPower={groupPower} modules={modules} sessions={sessions}
        requestExit={requestExit} startup={{ ...desktopStartup, settingsLoaded }} />
      <If when={modules.visibility?.state() === "ready" && !sessions.current() && floatingActionsVisible()}>
        <FloatingActions tools={tools} />
      </If>
      <HelperDialog />
      <If when={platform.os === "windows"}><WindowsChoice /></If>
    </Window>
  )
})
