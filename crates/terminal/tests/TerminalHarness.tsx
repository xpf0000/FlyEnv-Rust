// Runs the shipped TerminalPanel against the shipped native bridge with an
// isolated, history-free shell. Suitable for on-device keyboard and paste tests.
import { mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import { shellTerminal } from "../../../src/components/Terminal/Provider"
import TerminalPanel from "../../../src/components/Terminal"
import { nginxPackageTerminal } from "../../../src/modules/Nginx/Terminal"
import { Action } from "../../../src/components/UI/index"

function Harness() {
  const mode = signal<"shell" | "version" | null>(null)
  return (
    <View class="flex-1 bg-background p-3">
      <If
        when={mode()}
        else={
          <View class="flex-row gap-2">
            <Action label="Test shell" onPress={() => mode.set("shell")} />
            <Action label="Check Homebrew" onPress={() => mode.set("version")} />
          </View>
        }
      >
        {() => (
          <TerminalPanel
            target={
              mode() === "shell"
                ? shellTerminal("terminal-harness-shell", {
                    cwd: "/tmp",
                    env: {
                      SHELL: "/bin/sh",
                      HOME: "/tmp",
                      HISTFILE: "/dev/null",
                      LC_ALL: "en_US.UTF-8",
                      PS1: "$ ",
                    },
                  })
                : nginxPackageTerminal("version", false, undefined, "terminal-harness-version")
            }
            onClose={() => mode.set(null)}
            onExit={() => {}}
          />
        )}
      </If>
    </View>
  )
}

mount(() => (
  <Window id="main" title="FlyEnv Native PoC · Terminal" defaultSize={{ width: 820, height: 480 }}>
    {Harness}
  </Window>
))
