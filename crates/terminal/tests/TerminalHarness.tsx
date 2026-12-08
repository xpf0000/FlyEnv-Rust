// Runs the shipped TerminalPanel against the shipped native bridge with an
// isolated, history-free shell. Suitable for on-device keyboard and paste tests.
import { mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import { request } from "../../../src/bridge"
import TerminalPanel, { type TerminalAction } from "../../../src/Terminal"
import { Action } from "../../../src/ui"

function Harness() {
  const mode = signal<TerminalAction | null>(null)
  return <View class="flex-1 bg-background p-3">
    <If when={mode()} else={<View class="flex-row gap-2">
      <Action label="Test shell" onPress={() => mode.set("shell")}/>
      <Action label="Check Homebrew" onPress={() => mode.set("version")}/>
    </View>}>{() => <TerminalPanel action={mode()!} locale="en" theme="light"
      invoke={request} cwd="/tmp" env={mode() === "shell" ? {
        SHELL: "/bin/sh", HOME: "/tmp", HISTFILE: "/dev/null", LC_ALL: "en_US.UTF-8", PS1: "$ ",
      } : undefined}
      sessionKey={"terminal-harness-" + mode()} onClose={() => mode.set(null)} onExit={() => {}}/>}</If>
  </View>
}

mount(() => <Window id="main" title="FlyEnv Native PoC · Terminal" defaultSize={{ width: 820, height: 480 }}>{Harness}</Window>)
