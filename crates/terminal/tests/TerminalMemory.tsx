// AppKit measurement entry: the same idle process mounts 0, 1, then 5 real
// TerminalPanel instances. Every panel owns its own shell, PTY and native grid.
import { mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import { request } from "../../../src/bridge"
import { shellTerminal } from "../../../src/components/Terminal/Provider"
import TerminalPanel from "../../../src/components/Terminal"
import { Action } from "../../../src/components/UI/index"

function MemoryMeasurement() {
  const keys = signal<number[]>([])
  return (
    <View class="flex-1 gap-1 bg-background p-2">
      <View class="flex-row gap-2">
        <Action
          label="Add terminal"
          onPress={() => keys.update((all) => [...all, all.length + 1])}
        />
        <Action
          label="End all terminals"
          onPress={() => {
            void request("terminal.closeAll").then(() => keys.set([]))
          }}
        />
      </View>
      <Each of={keys()} key={(id) => id}>
        {(id) => (
          <TerminalPanel
            target={shellTerminal("memory-" + id(), {
              cwd: "/tmp",
              env: {
                SHELL: "/bin/sh",
                HOME: "/tmp",
                HISTFILE: "/dev/null",
                LC_ALL: "en_US.UTF-8",
                PS1: "$ ",
              },
            })}
            onClose={() => {}}
            onExit={() => {}}
          />
        )}
      </Each>
    </View>
  )
}
mount(() => (
  <Window
    id="main"
    title="FlyEnv · PTY memory measurement"
    defaultSize={{ width: 1000, height: 800 }}
  >
    {MemoryMeasurement}
  </Window>
))
