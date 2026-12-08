import { colorScheme, View } from "nsh"
import { Dialog } from "nsh/base"
import { request } from "../../bridge"
import { t, locale } from "../../i18n"
import TerminalPanel from "../../Terminal"
import { Action, Header, IconButton } from "../../ui"
import type { TerminalSessions } from "./Sessions"

export function SessionView(p: { sessions: TerminalSessions }) {
  const active = () => (p.sessions.current() ? [p.sessions.current()!] : [])
  return (
    <Each of={active()} key={(session) => session.target.key}>
      {(item) => {
        const target = item().target
        let id: number | undefined
        return (
          <TerminalPanel
            action={target.action}
            sessionKey={target.key}
            title={target.title()}
            theme={() => (colorScheme() === "dark" ? "dark" : "light")}
            locale={locale}
            invoke={request}
            resumeOnly={item().resume}
            confirmed={!item().resume && target.confirmed === true}
            onOpened={(newId) => {
              id = newId
              p.sessions.opened(target, newId)
            }}
            onEnd={() => {
              if (id !== undefined) p.sessions.ended(id)
            }}
            onExit={(code) => {
              if (id !== undefined) p.sessions.exited(id, code)
            }}
            onClose={() => p.sessions.hide()}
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
        <Each of={p.sessions.known()} key={(item) => item.id}>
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
