import { View } from "nsh"
import { t } from "../../lang/index"
import type { AppModules } from "../../core/AppModules"
import { IconButton } from "../../components/UI/index"
import { SessionView } from "../../components/Terminal/Presentation"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import Router from "../Router"
import { MessageLayer } from "../../components/UI/MessageLayer"
import { Notification } from "./Notifications"

export default function Main(p: {
  modules: AppModules
  sessions: TerminalSessions
  folded: boolean
}) {
  return (
    <View
      class="min-w-0 flex-1 bg-background"
      style={{ paddingLeft: 14, paddingRight: 22, paddingTop: 20, paddingBottom: 20, gap: 20 }}
    >
      <If when={!!p.sessions.current()} else={<Router modules={p.modules} />}>
        <SessionView sessions={p.sessions} />
      </If>
      <If when={!p.sessions.current() && (!p.modules.visibility || p.modules.visibility.state() === "ready")}>
        <View class="absolute bottom-1 right-1">
          <IconButton
            name="terminal"
            id="terminal-open"
            label={t("terminal")}
            onPress={() => p.sessions.open()}
          />
        </View>
      </If>
      <Notification folded={p.folded} />
      <MessageLayer />
    </View>
  )
}
