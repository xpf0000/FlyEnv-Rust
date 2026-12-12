import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { SessionView } from "../../src/components/Terminal/Presentation"
import type { TerminalBatch, TerminalRequest } from "../../src/components/Terminal/Provider"
import { TerminalSessions } from "../../src/components/Terminal/Sessions"
import { Action } from "../../src/components/UI/index"

function Fixture() {
  const events = signal<string[]>([])
  const record = (value: string) => events.update((history) => [...history, value])
  function source(name: string) {
    let code: number | null = null
    const snapshot = (after: number): TerminalBatch => ({
      data: after === 0 ? name + "-output\r\n" : "",
      next: 1,
      code,
      signal: null,
      canceled: false,
      finished: code !== null,
      truncated: false,
      more: false,
      error: null,
    })
    const target: TerminalRequest = {
      namespace: name,
      key: "same",
      title: () => name + "-title",
      observeWhileHidden: true,
      open: async (size) => {
        record(name + (size.resumeOnly ? "-resume" : "-open"))
        // Independent providers deliberately return the same numeric handle.
        return { id: 1, pid: 123, resumed: size.resumeOnly }
      },
      onExit: (result) => record(name + "-exit-" + result),
      channel: {
        read: async (_, after) => snapshot(after),
        write: async (_, data) => record(name + "-input-" + data),
        resize: async () => {},
        close: async () => {
          code ??= 0
          return snapshot(1)
        },
      },
    }
    return {
      target,
      finish: () => {
        code = 17
      },
    }
  }
  const alpha = source("alpha"),
    beta = source("beta")
  const sessions = new TerminalSessions(() => {}, alpha.target)
  return (
    <View class="flex-1">
      <View class="flex-row">
        <Action label="Open alpha" onPress={() => sessions.show(alpha.target)} />
        <Action label="Open beta" onPress={() => sessions.show(beta.target)} />
        <Action label="Resume alpha" onPress={() => sessions.show(alpha.target, true)} />
        <Action
          label="Finish alpha"
          onPress={() => {
            alpha.finish()
            sessions.tick()
          }}
        />
      </View>
      <Text>{events().join(" / ")}</Text>
      <SessionView sessions={sessions} />
    </View>
  )
}
mount(() => (
  <Window id="main" title="Terminal providers">
    {Fixture}
  </Window>
))
