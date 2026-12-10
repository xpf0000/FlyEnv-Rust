import { mount, platform } from "nsh"
import { Application, displays, Menu, Window } from "nsh/desktop"
import AppShell from "./src/app/AppShell"
import { modules, sessions, requestExit, closeSessions, groupPower } from "./src/app/Composition"

Application.on("quitRequest", () => {
  void requestExit()
})
Application.on("quit", async () => {
  await closeSessions()
})
if (platform.os !== "macos") Menu.setMenuBar("autoHide")

mount(() => {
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
        void requestExit()
      }}
      restoreBounds
    >
      <AppShell groupPower={groupPower} modules={modules} sessions={sessions} requestExit={requestExit} />
    </Window>
  )
})
