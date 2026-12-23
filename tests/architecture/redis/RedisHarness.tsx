import { mount, platform, signal, Text, View } from "nsh"
import { Window, Application } from "nsh/desktop"
import { AppModules, buildNavigation } from "../../../src/core/AppModules"
import { shellTerminal, type TerminalRequest } from "../../../src/components/Terminal/Provider"
import { Action } from "../../../src/components/UI"
import { TerminalSessions } from "../../../src/components/Terminal/Sessions"
import AppShell from "../../../src/app/AppShell"
import { createExitHandler } from "../../../src/app/Lifecycle"
import { createNginxModule } from "../../../src/modules/Nginx/Module"
import { createNodeModule } from "../../../src/modules/Nodejs/Module"
import { createRedisModule } from "../../../src/modules/Redis/Module"
import { visibilityStorage } from "../../../src/store/ModuleVisibility"
import { createSetupModule } from "../../../src/modules/Setup/Module"
import { request } from "../../../src/bridge"
import { fail } from "../../../src/core/Notification"

const exits = signal<string[]>([])
class RecordedSessions extends TerminalSessions {
  override show(source: TerminalRequest, resume = false) {
    return super.show(
      {
        ...source,
        onExit(code) {
          exits.update((all) => [
            ...all,
            [source.namespace ?? "global", source.key, code].join("/"),
          ])
          source.onExit?.(code)
        },
      },
      resume,
    )
  }
}
const sessions = new RecordedSessions(() => {
  for (const module of modules.all()) module.refreshInstalled?.()
})
const osName = platform.os === "macos" ? "macOS" : platform.os === "windows" ? "Windows" : "Linux"
const modules: AppModules = new AppModules(
  osName,
  buildNavigation([createNginxModule(sessions), createRedisModule(sessions, "validation"), createNodeModule(sessions, () => modules.openSettings("licenses")), createSetupModule(() => modules)]),
  visibilityStorage,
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
    <View class="flex-1">
      <AppShell modules={modules} sessions={sessions} requestExit={exit} />
      {/* Exercise two namespaces with the same shell key without a production package shortcut. */}
      <Action id="fixture-nginx-shell" label="Nginx shell fixture" onPress={() => sessions.show({
        ...shellTerminal("shell", { module: "nginx" }),
        title: () => "Nginx · Terminal",
      })} />
      <Text>{exits().join(" · ")}</Text>
    </View>
  </Window>
))
