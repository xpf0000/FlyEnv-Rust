import { View } from "nsh"
import { Dialog } from "nsh/base"
import { t } from "../../lang/index"
import { terminalIdentity } from "./Provider"
import TerminalPanel from "./index"
import { Action, Header, IconButton } from "../UI/index"
import type { TerminalSessions } from "./Sessions"

export function SessionView(p: { sessions: TerminalSessions }) {
  const active = () => (p.sessions.current() ? [p.sessions.current()!] : [])
  return (
    <Each of={active()} key={(session) => session.generation}>
      {(item) => {
        const target = item().target
        const active = item()
        return (
          <TerminalPanel
            target={target}
            resumeOnly={active.resume}
            onEnd={(id) => {
              p.sessions.ended(target, id)
            }}
            onExit={(id, code, canceled) => {
              p.sessions.exited(target, id, code, canceled)
            }}
            onClose={() => {
              if (p.sessions.current() === active) p.sessions.hide()
            }}
          />
        )
      }}
    </Each>
  )
}
export function SessionChooser(p: { sessions: TerminalSessions }) {
  return (
    <Dialog
      open={p.sessions.chooser()}
      onOpenChange={() => p.sessions.chooser.set(false)}
      animation="fade"
      accessibilityLabel={t("terminal")}
      class="rounded-lg border border-border bg-card p-4"
      backdropClass="bg-overlay"
    >
      <View class="gap-3" style={{ width: 360 }}>
        <Header
          label={t("terminal")}
          right={
            <IconButton
              name="close"
              label={t("close")}
              onPress={() => p.sessions.chooser.set(false)}
            />
          }
        />
        <Each of={p.sessions.known()} key={(item) => terminalIdentity(item.target)}>
          {(item) => (
            <Action
              label={item().target.title()}
              onPress={() => p.sessions.show(item().target, true)}
            />
          )}
        </Each>
        <If when={!p.sessions.find(p.sessions.shell)}>
          <Action label={t("newTerminal")} onPress={() => p.sessions.show(p.sessions.shell)} />
        </If>
      </View>
    </Dialog>
  )
}
