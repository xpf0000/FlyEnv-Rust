import { effect, LayoutAnimation, reduceMotion, signal, untracked, View, windowSize } from "nsh"
import type { AppModules, GroupPower } from "../core/AppModules"
import type { TerminalSessions } from "../components/Terminal/Sessions"
import { SessionChooser } from "../components/Terminal/Presentation"
import { Onboarding } from "./Onboarding/Index"
import { Empty } from "../components/UI/index"
import { t } from "../lang/index"
import { bootstrap, type DesktopStartup } from "./Bootstrap"
import Aside from "./layout/Aside"
import Main from "./layout/Main"
import { Activity } from "./layout/Notifications"
import TitleBar from "./layout/TitleBar"
import { AppLogDrawer } from "./layout/AppLog"

export default function AppShell(p: {
  modules: AppModules
  startup?: DesktopStartup
  groupPower?: GroupPower
  sessions: TerminalSessions
  requestExit: () => Promise<void>
}) {
  const canExpand = () => windowSize().width >= 960
  const folded = signal(!canExpand())
  const setFolded = (value: boolean) => {
    if (folded() === value) return
    if (!reduceMotion())
      LayoutAnimation.configureNext({ duration: 300, update: { type: "easeInEaseOut" } })
    folded.set(value)
  }
  effect(() => {
    if (!canExpand()) setFolded(true)
  })
  const appLog = signal(false)
  const activity = signal(false)
  const navigate = (id: string) => {
    void p.modules.navigate(id).then(opened => {
      if (opened && p.modules.activeId() === id) p.sessions.hide()
    })
  }
  bootstrap(p.modules, p.sessions, p.startup)
  let warmed = false
  effect(() => {
    if (warmed || (p.modules.visibility && p.modules.visibility.state() !== "ready")) return
    warmed = true
    untracked(() => { void p.groupPower?.warm() })
  })
  return (
    <If when={p.modules.visibility?.state() !== "loading"} else={<Empty label={t("loading")} />}>
      <If when={p.modules.visibility?.state() !== "onboarding"} else={<Onboarding modules={p.modules} />}>
        <View class="flex-1 min-w-0 flex-row bg-background">
          <Aside modules={p.modules} folded={folded()} navigate={navigate} activity={() => activity.set(true)}>
            <TitleBar openAppLog={() => appLog.set(true)} groupPower={p.groupPower} folded={folded()} canExpand={canExpand()} fold={() => setFolded(!folded())}
              exit={() => void p.requestExit()} />
          </Aside>
          <Main modules={p.modules} sessions={p.sessions} />
          <SessionChooser sessions={p.sessions} />
          <If when={appLog()}>
            <AppLogDrawer close={() => appLog.set(false)} />
          </If>
          <Activity open={activity()} close={() => activity.set(false)} />
          <View testID="window-drag-region" desktop={{ windowDrag: true }}
            class="absolute top-0 left-0 right-0 h-6" />
        </View>
      </If>
    </If>
  )
}
