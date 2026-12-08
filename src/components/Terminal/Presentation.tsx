import { View } from "nsh"
import { Dialog } from "nsh/base"
import { t } from "../../lang/index"
import TerminalPanel from "./index"
import { Action, Header, IconButton } from "../UI/index"
import type { TerminalSessions } from "./Sessions"

export function SessionView(p: { sessions: TerminalSessions }) {
  const active = () => (p.sessions.current() ? [p.sessions.current()!] : [])
  return (
    <Each of={active()} key={(session) => session.target.key}>
      {(item) => {
        const target = item().target
        const active = item()
        const epoch = p.sessions.lifecycleGeneration
        return (
          <TerminalPanel
            target={target}
            resumeOnly={active.resume}
            onOpened={(id) => {
              if (epoch === p.sessions.lifecycleGeneration) p.sessions.opened(target, id)
            }}
            onEnd={(id) => {
              if (epoch === p.sessions.lifecycleGeneration) p.sessions.ended(target.key, id)
            }}
            onExit={(id, code) => {
              if (epoch === p.sessions.lifecycleGeneration) p.sessions.exited(target.key, id, code)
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
        <Each of={p.sessions.known()} key={(item) => item.target.key}>
          {(item) => (
            <Action
              label={item().target.title()}
              onPress={() => p.sessions.show(item().target, true)}
            />
          )}
        </Each>
        <If when={!p.sessions.known().some((item) => item.target.key === p.sessions.shell.key)}>
          <Action label={t("newTerminal")} onPress={() => p.sessions.show(p.sessions.shell)} />
        </If>
      </View>
    </Dialog>
  )
}
