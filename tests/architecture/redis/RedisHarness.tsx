import { mount, platform } from "nsh"
import { Window, Application } from "nsh/desktop"
import { AppModules, buildNavigation } from "../../../src/core/AppModules"
import { TerminalSessions } from "../../../src/components/Terminal/Sessions"
import AppShell from "../../../src/app/AppShell"
import { createExitHandler } from "../../../src/app/Lifecycle"
import { createNginxModule } from "../../../src/modules/Nginx/Module"
import { createRedisModule } from "../../../src/modules/Redis/Module"
import { setupModule } from "../../../src/modules/Setup/Module"
import { request } from "../../../src/bridge"
import { fail } from "../../../src/core/Notification"

const sessions = new TerminalSessions(() => {
  for (const module of modules.all()) module.refreshInstalled?.()
})
const osName = platform.os === "macos" ? "macOS" : platform.os === "windows" ? "Windows" : "Linux"
const modules = new AppModules(
  osName,
  buildNavigation([createNginxModule(sessions), createRedisModule(sessions), setupModule]),
)
modules.reset("redis")
const exit = createExitHandler(
  () => modules.all(),
  async () => true,
  async () => {
    await request("application.shutdown")
    Application.quit()
  },
  fail,
)
Application.on("quit", async () => {
  await request("application.shutdown")
})
mount(() => (
  <Window
    id="main"
    title="FlyEnv · Redis architecture validation"
    defaultSize={{ width: 1200, height: 800 }}
    onClosePress={() => void exit()}
    closeOnPress={false}
  >
    <AppShell modules={modules} sessions={sessions} requestExit={exit} />
  </Window>
))
