import { signal, View, windowSize } from "nsh"
import type { AppModules } from "../core/AppModules"
import type { TerminalSessions } from "../components/Terminal/Sessions"
import { SessionChooser } from "../components/Terminal/Presentation"
import { bootstrap } from "./Bootstrap"
import Aside from "./layout/Aside"
import Main from "./layout/Main"
import { Activity } from "./layout/Notifications"
import TitleBar from "./layout/TitleBar"

export default function AppShell(p: {
  modules: AppModules
  sessions: TerminalSessions
  requestExit: () => Promise<void>
}) {
  const manualFold = signal(false)
  const folded = () => manualFold() || windowSize().width < 960
  const activity = signal(false)
  const navigate = (id: string) => {
    if (p.modules.select(id)) p.sessions.hide()
  }
  const groupService = () =>
    p.modules.selected()?.service ?? p.modules.all().find((item) => item.service)?.service
  bootstrap(p.modules, p.sessions)
  return (
    <View class="flex-1 min-w-0 flex-row bg-background">
      <Aside modules={p.modules} folded={folded()} navigate={navigate}>
        <TitleBar
          folded={folded()}
          service={groupService()}
          fold={() => manualFold.update((v) => !v)}
          exit={() => void p.requestExit()}
          activity={() => activity.set(true)}
        />
      </Aside>
      <Main modules={p.modules} sessions={p.sessions} folded={folded()} />
      <SessionChooser sessions={p.sessions} />
      <Activity open={activity()} close={() => activity.set(false)} />
      <View
        testID="window-drag-region"
        desktop={{ windowDrag: true }}
        class="absolute top-0 left-0 right-0 h-[18px]"
      />
    </View>
  )
}
