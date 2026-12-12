import { terminalFamily } from "../../store/Editor"
import { cleanup, Text, View } from "nsh"
import { Terminal, type TerminalRef } from "nsh/base"
import { t } from "../../lang/index"
import { Action } from "../UI/index"
import type { TerminalRequest } from "./Provider"
import { TerminalSession } from "./Session"

interface Props {
  target: TerminalRequest
  resumeOnly?: boolean
  onClose: () => void
  onOpened?: (id: number) => void
  onExit?: (id: number, code: number, canceled: boolean) => void
  onEnd?: (id: number) => void
}

export default function TerminalPanel(props: Props) {
  let view: TerminalRef | undefined
  const session = new TerminalSession(props.target, {
    opened: props.onOpened,
    exited: props.onExit,
    ended: (id) => {
      props.onEnd?.(id)
      props.onClose()
    },
    focus: () => view?.focus(),
    reset: () => view?.reset(),
    output: (data) => view?.write(data),
  })
  cleanup(() => session.detach())
  return (
    <View class="flex-1 min-h-0 min-w-0 rounded-md border border-border bg-card overflow-hidden">
      <View class="min-h-10 flex-row items-center gap-2 border-b border-border px-3 py-1">
        <Text class="flex-1 text-sm font-medium text-foreground">{props.target.title()}</Text>
        <If when={session.exitCode() !== null}>
          <Text
            class={!session.canceled() && session.exitCode() === 0 ? "text-xs text-success" : "text-xs text-destructive"}
          >
            {t(session.canceled() ? "terminalCanceled" : "terminalExit", { code: session.exitCode() ?? 0 })}
          </Text>
        </If>
        <Action id="terminal-hide" label={t("terminalHide")} onPress={props.onClose} />
        <Action
          id="terminal-end"
          label={t("terminalEnd")}
          disabled={!session.ready()}
          onPress={() => {
            void session.end()
          }}
        />
      </View>
      <If when={session.error()}>
        <Text class="select-text px-3 py-1 text-xs text-destructive">{session.error()}</Text>
      </If>
      <If when={session.truncated()}>
        <Text class="px-3 py-1 text-xs text-muted-foreground">{t("terminalTruncated")}</Text>
      </If>
      <Terminal
        testID="terminal-surface"
        accessibilityLabel={t("terminal")}
        scrollback={3000}
        class="flex-1 min-h-0 bg-card px-2 py-1"
        cursorClass="bg-foreground/60"
        fontFamily={terminalFamily()}
        fontSize={14}
        lineHeight={17}
        ref={(r) => {
          if (!view) {
            view = r
            void session.attach(props.resumeOnly === true)
          }
        }}
        onData={({ data }) => session.write(data)}
        onResize={({ cols, rows }) => session.resize({ cols, rows })}
      />
    </View>
  )
}
